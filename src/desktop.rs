use crate::{portable, Mode};
use std::{mem::size_of, ptr::null_mut, sync::OnceLock};
use windows_sys::{
    core::{s, w, PCWSTR},
    Win32::{
        Foundation::*,
        System::LibraryLoader::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

const CLASS: PCWSTR = w!("ClearTaskBar.Tray");
const TRAY: u32 = WM_APP + 1;
const CHECK: usize = 101;
const EXIT: usize = 100;
static RECREATED: OnceLock<u32> = OnceLock::new();

// Undocumented user32 ABI. Resolve at runtime so an unavailable export
// doesn't prevent the app from displaying a useful compatibility error.
#[repr(C)]
struct Accent {
    state: i32,
    flags: u32,
    color: u32,
    animation: u32,
}

#[repr(C)]
struct Attribute {
    kind: i32,
    data: *mut Accent,
    bytes: usize,
}

type SetAttribute = unsafe extern "system" fn(HWND, *mut Attribute) -> i32;

unsafe fn apply_native(mode: Mode) -> Result<(), PCWSTR> {
    let proc = GetProcAddress(
        GetModuleHandleW(w!("user32.dll")),
        s!("SetWindowCompositionAttribute"),
    );
    let set: Option<SetAttribute> = std::mem::transmute(proc);
    let (state, color) = mode.accent();
    let mut accent = Accent {
        state,
        flags: 0,
        color,
        animation: 0,
    };
    let mut attr = Attribute {
        kind: 19,
        data: &mut accent,
        bytes: size_of::<Accent>(),
    }; // WCA_ACCENT_POLICY
    let bars = taskbars();
    let mut failed = false;
    for &bar in &bars {
        failed |= !crate::fade::update(bar, mode == Mode::Fade);
        if mode == Mode::Fade {
            // Clear the prior accent if available. Fade works independently.
            if let Some(set) = set {
                set(bar, &mut attr);
            }
        } else {
            failed |= set.is_none_or(|set| set(bar, &mut attr) == 0);
            if mode == Mode::Default {
                PostMessageW(bar, WM_DWMCOMPOSITIONCHANGED, 0, 0);
            }
        }
    }
    let found = !bars.is_empty();
    if !found {
        Err(w!(
            "No Windows taskbar found. Try again once Explorer is running."
        ))
    } else if failed {
        Err(w!("Windows rejected the effect on at least one taskbar."))
    } else {
        Ok(())
    }
}

unsafe fn taskbars() -> Vec<HWND> {
    let mut bars = Vec::new();
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut bar = null_mut();
        loop {
            bar = FindWindowExW(null_mut(), bar, class, std::ptr::null());
            if bar.is_null() {
                break;
            }
            bars.push(bar);
        }
    }
    bars
}

unsafe fn check(hwnd: HWND) {
    let bars = taskbars();
    let modern = bars
        .iter()
        .filter(|&&bar| {
            !FindWindowExW(
                bar,
                null_mut(),
                w!("Windows.UI.Composition.DesktopWindowContentBridge"),
                std::ptr::null(),
            )
            .is_null()
        })
        .count();
    let engine = if portable::running() {
        "TranslucentTB 2026.4 process running"
    } else {
        "Native Win32"
    };
    let report = format!("ClearTaskBar {}\nTaskbars found: {}\nWith composition bridge: {modern}\nMode: {:?}\n{engine}",env!("CARGO_PKG_VERSION"), bars.len(), current(hwnd));
    let wide: Vec<_> = report.encode_utf16().chain([0]).collect();
    MessageBoxW(
        hwnd,
        wide.as_ptr(),
        w!("Taskbar check"),
        MB_OK | MB_ICONINFORMATION,
    );
}

unsafe fn warn(text: PCWSTR) {
    MessageBoxW(null_mut(), text, w!("ClearTaskBar"), MB_OK | MB_ICONWARNING);
}

unsafe fn icon(hwnd: HWND, action: u32) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
        uCallbackMessage: TRAY,
        hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
        ..Default::default()
    };
    for (slot, ch) in data
        .szTip
        .iter_mut()
        .zip("ClearTaskBar - click for effects".encode_utf16())
    {
        *slot = ch;
    }
    Shell_NotifyIconW(action, &data) != 0
}

unsafe fn current(hwnd: HWND) -> Mode {
    Mode::from_id(GetWindowLongPtrW(hwnd, GWLP_USERDATA)).unwrap_or(Mode::Default)
}

const WATCH: usize = 7;

unsafe fn change(hwnd: HWND, mode: Mode) -> Result<(), PCWSTR> {
    let previous = current(hwnd);
    if portable::external() {
        return Err(w!(
            "Please exit the other TranslucentTB instance before applying an effect."
        ));
    }
    if mode == Mode::Clear && portable::running() {
        return Ok(());
    }
    portable::stop()?;
    KillTimer(hwnd, WATCH);
    if previous != Mode::Clear && previous != Mode::Default && mode == Mode::Clear {
        apply_native(Mode::Default)?;
    }
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
    if mode == Mode::Clear {
        portable::start()?;
        SetTimer(hwnd, WATCH, 1500, None);
    } else if mode != Mode::Default || previous != Mode::Clear {
        if let Err(reason) = apply_native(mode) {
            let _ = apply_native(Mode::Default);
            return Err(reason);
        }
    }
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, mode as isize);
    Ok(())
}

unsafe fn select(hwnd: HWND, mode: Mode) {
    if let Err(reason) = change(hwnd, mode) {
        warn(reason);
    }
}

unsafe fn menu(hwnd: HWND) {
    let popup = CreatePopupMenu();
    let mut point = POINT::default();
    if popup.is_null() || GetCursorPos(&mut point) == 0 {
        if !popup.is_null() {
            DestroyMenu(popup);
        }
        warn(w!("Cannot open the tray menu. ClearTaskBar will exit."));
        DestroyWindow(hwnd);
        return;
    }
    for (mode, label) in [
        (Mode::Clear, w!("Clear (TranslucentTB 2026.4)")),
        (Mode::Classic, w!("Clear (classic Win32)")),
        (Mode::Smoke, w!("Smoke (50% black)")),
        (
            Mode::Fade,
            w!("Fade entire bar including icons (65% opacity)"),
        ),
        (Mode::Default, w!("Windows default")),
    ] {
        if mode == Mode::Clear && !portable::bundled() {
            continue;
        }
        let flags = if mode as isize == GetWindowLongPtrW(hwnd, GWLP_USERDATA) {
            MF_CHECKED
        } else {
            MF_STRING
        };
        AppendMenuW(popup, flags, mode as usize, label);
    }
    AppendMenuW(popup, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(popup, MF_STRING, CHECK, w!("Taskbar check..."));
    AppendMenuW(popup, MF_STRING, EXIT, w!("Restore and exit"));
    SetForegroundWindow(hwnd);
    let command = TrackPopupMenu(
        popup,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        hwnd,
        std::ptr::null(),
    );
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(popup);
    if command as usize == EXIT {
        DestroyWindow(hwnd);
    } else if command as usize == CHECK {
        check(hwnd);
    } else if let Some(mode) = Mode::from_id(command as isize) {
        select(hwnd, mode);
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        TRAY if matches!(lp as u32, WM_LBUTTONUP | WM_RBUTTONUP) => menu(hwnd),
        WM_TIMER if wp == WATCH => {
            if !portable::running() {
                KillTimer(hwnd, WATCH);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Mode::Default as isize);
                warn(w!("TranslucentTB exited. Clear is off. If unexpected, check the Windows 11 requirements in README.md."));
            }
        }
        WM_DESTROY => {
            KillTimer(hwnd, WATCH);
            let restored = if current(hwnd) == Mode::Clear || portable::running() {
                portable::stop()
            } else if current(hwnd) != Mode::Default {
                apply_native(Mode::Default)
            } else {
                Ok(())
            };
            icon(hwnd, NIM_DELETE);
            if let Err(reason) = restored {
                warn(reason);
            }
            PostQuitMessage(0);
        }
        _ if RECREATED.get() == Some(&msg) => {
            if !icon(hwnd, NIM_ADD) && !icon(hwnd, NIM_MODIFY) {
                DestroyWindow(hwnd);
            } else if current(hwnd) != Mode::Default {
                select(hwnd, current(hwnd));
            }
        }
        WM_DISPLAYCHANGE if current(hwnd) != Mode::Default => select(hwnd, current(hwnd)),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

pub fn run() {
    // A hidden top-level window receives shell broadcasts on the tray thread.
    unsafe {
        if !FindWindowW(CLASS, std::ptr::null()).is_null() {
            warn(w!(
                "ClearTaskBar is already running. Check the tray overflow menu."
            ));
            return;
        }
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: GetModuleHandleW(std::ptr::null()),
            lpszClassName: CLASS,
            ..Default::default()
        };
        let recreated = RegisterWindowMessageW(w!("TaskbarCreated"));
        if recreated == 0 || RegisterClassW(&class) == 0 {
            warn(w!("Could not initialize the tray window."));
            return;
        }
        let _ = RECREATED.set(recreated);
        let hwnd = CreateWindowExW(
            0,
            CLASS,
            w!("ClearTaskBar"),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            std::ptr::null(),
        );
        if hwnd.is_null() || !icon(hwnd, NIM_ADD) {
            warn(w!(
                "Could not create the tray icon. Check that Explorer is running."
            ));
            return;
        }
        select(
            hwnd,
            if portable::bundled() {
                Mode::Clear
            } else {
                Mode::Classic
            },
        );
        let mut msg = MSG::default();
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => {
                    DestroyWindow(hwnd);
                    break;
                }
                0 => break,
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}
