use crate::{shared::*, targets};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ptr::{null, null_mut},
};
use windows::{
    core::{implement, IInspectable, Interface, Result, Weak},
    Win32::UI::Xaml::Diagnostics::*,
    UI::Xaml::{
        DependencyObject, DependencyProperty, FrameworkElement, Media::VisualTreeHelper, UIElement,
    },
};
use windows_sys::Win32::{Foundation::*, System::LibraryLoader::*, UI::WindowsAndMessaging::*};

#[implement(IVisualTreeServiceCallback)]
pub struct Watcher {
    pub diagnostics: IXamlDiagnostics,
}

struct Shape {
    part: targets::Part,
    element: Weak<UIElement>,
    saved: Option<IInspectable>,
}

impl Shape {
    fn update(&mut self, element: &UIElement, clear: bool) -> Result<()> {
        if self.saved.is_some() == clear {
            if clear && element.Opacity()? != 0.0 {
                element.SetOpacity(0.0)?;
            }
            return Ok(());
        }
        let property = UIElement::OpacityProperty()?;
        let obj: DependencyObject = element.cast()?;
        if clear {
            let local = obj.ReadLocalValue(&property)?;
            element.SetOpacity(0.0)?;
            self.saved = Some(local);
        } else if let Some(local) = self.saved.as_ref() {
            if *local == DependencyProperty::UnsetValue()? {
                obj.ClearValue(&property)?;
            } else {
                obj.SetValue(&property, local)?;
            }
            self.saved = None;
        }
        Ok(())
    }
}

thread_local! {
    static SHAPES: RefCell<HashMap<u64,Shape>> = RefCell::new(HashMap::new());
    static WINDOW:Cell<HWND> = const {Cell::new(null_mut())};
}

fn in_taskbar(mut parent: DependencyObject) -> bool {
    for _ in 0..32 {
        if let Ok(name) = parent.cast::<FrameworkElement>().and_then(|e| e.Name()) {
            if targets::frame(name.as_wide()) {
                return true;
            }
        }
        let Ok(next) = VisualTreeHelper::GetParent(&parent) else {
            break;
        };
        parent = next;
    }
    false
}

impl IVisualTreeServiceCallback_Impl for Watcher {
    fn OnVisualTreeChange(
        &self,
        relation: &ParentChildRelation,
        element: &VisualElement,
        mutation: VisualMutationType,
    ) -> Result<()> {
        if mutation == Remove {
            let old = SHAPES.with_borrow_mut(|map| map.remove(&element.Handle));
            if let Some(mut shape) = old {
                if let Some(el) = shape.element.upgrade() {
                    let _ = shape.update(&el, false);
                }
                unsafe {
                    PostMessageW(WINDOW.get(), REFRESH, 0, 0);
                }
            }
        } else if mutation == Add {
            let Some(part) = targets::background(element.Type.as_wide(), element.Name.as_wide())
            else {
                return Ok(());
            };
            let get = |handle| unsafe { self.diagnostics.GetIInspectableFromHandle(handle) };
            let Ok(parent) = get(relation.Parent).and_then(|p| p.cast()) else {
                return Ok(());
            };
            if !in_taskbar(parent) {
                return Ok(());
            }
            let Ok(weak) = get(element.Handle)
                .and_then(|o| o.cast::<UIElement>())
                .and_then(|el| el.downgrade())
            else {
                return Ok(());
            };
            unsafe {
                let window = listener();
                if !window.is_null() {
                    SHAPES.with_borrow_mut(|map| {
                        map.entry(element.Handle).or_insert(Shape {
                            part,
                            element: weak,
                            saved: None,
                        });
                    });
                    PostMessageW(window, REFRESH, 0, 0);
                }
            }
        }
        Ok(())
    }
}

unsafe fn listener() -> HWND {
    if !WINDOW.get().is_null() {
        return WINDOW.get();
    }
    let mut module = null_mut();
    if GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
        procedure as *const () as _,
        &mut module,
    ) == 0
    {
        return null_mut();
    }
    let class = WNDCLASSW {
        lpfnWndProc: Some(procedure),
        hInstance: module,
        lpszClassName: LISTENER,
        ..Default::default()
    };
    RegisterClassW(&class);
    let hwnd = CreateWindowExW(
        0,
        LISTENER,
        null(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        null_mut(),
        module,
        null(),
    );
    WINDOW.set(hwnd);
    hwnd
}

unsafe fn requested() -> bool {
    let controller = FindWindowW(CONTROLLER, null());
    !controller.is_null() && !GetPropW(controller, ACTIVE).is_null()
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if requested() => 0,
        WM_TIMER | REFRESH => {
            let clear = requested();
            // XAML calls may cause nested notifications. Do not hold a
            // RefCell borrow while calling into the framework.
            let mut shapes = SHAPES.take();
            let mut applied = 0;
            shapes.retain(|_, shape| {
                let Some(el) = shape.element.upgrade() else {
                    return false;
                };
                if shape.update(&el, clear).is_ok() && clear && shape.part == targets::Part::Fill {
                    applied += 1;
                }
                true
            });
            SHAPES.with_borrow_mut(|map| map.extend(shapes));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, applied);
            if clear {
                SetTimer(hwnd, 1, 1500, None);
            } else {
                KillTimer(hwnd, 1);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
