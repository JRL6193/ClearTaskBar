// Optional whole-window fade. Never overwrite another app's layered style.
use std::cell::RefCell;
use windows_sys::Win32::{Foundation::*, UI::WindowsAndMessaging::*};

thread_local! {
    static OWNED: RefCell<Vec<(HWND, u32)>> = const { RefCell::new(Vec::new()) };
}

unsafe fn set_layered(bar: HWND, style: u32) -> bool {
    SetLastError(0);
    SetWindowLongW(bar, GWL_EXSTYLE, style as i32) != 0 || GetLastError() == 0
}

pub unsafe fn update(bar: HWND, fade: bool) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(bar, &mut pid);
    if pid == 0 {
        return false;
    }
    let key = (bar, pid);
    SetLastError(0);
    let style = GetWindowLongW(bar, GWL_EXSTYLE) as u32;
    if style == 0 && GetLastError() != 0 {
        return false;
    }
    let owned = OWNED.with_borrow(|bars| bars.contains(&key));
    if !fade {
        if !owned {
            return true;
        }
        if style & WS_EX_LAYERED != 0 {
            SetLayeredWindowAttributes(bar, 0, 255, LWA_ALPHA);
            if !set_layered(bar, style & !WS_EX_LAYERED) {
                return false;
            }
            windows_sys::Win32::Graphics::Gdi::InvalidateRect(bar, std::ptr::null(), 1);
        }
        OWNED.with_borrow_mut(|bars| bars.retain(|b| *b != key));
        return true;
    }
    if style & WS_EX_LAYERED != 0 {
        if !owned {
            return false;
        }
    } else if !set_layered(bar, style | WS_EX_LAYERED) {
        return false;
    }
    if !owned {
        OWNED.with_borrow_mut(|bars| bars.push(key));
    }
    if SetLayeredWindowAttributes(bar, 0, 166, LWA_ALPHA) == 0 {
        update(bar, false);
        return false;
    }
    true
}
