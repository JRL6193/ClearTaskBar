// TranslucentTB runs as an independent application with a private settings file.
// Keep its tray icon available so the user can always exit it separately.
use std::{
    cell::RefCell,
    path::PathBuf,
    process::{Child, Command},
    time::{Duration, Instant},
};
use windows_sys::{
    core::{w, PCWSTR},
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
};

thread_local! {
    static CHILD: RefCell<Option<Child>> = const { RefCell::new(None) };
}

fn folder() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .parent()?
            .join("TranslucentTB-2026.4"),
    )
}

pub fn bundled() -> bool {
    folder().is_some_and(|dir| dir.is_dir())
}

unsafe fn tray() -> HWND {
    FindWindowW(w!("TrayWindow"), w!("TranslucentTB"))
}

pub unsafe fn external() -> bool {
    !tray().is_null() && !running()
}

pub fn running() -> bool {
    CHILD.with_borrow_mut(|slot| {
        if let Some(child) = slot {
            if matches!(child.try_wait(), Ok(Some(_))) {
                *slot = None;
            }
        }
        slot.is_some()
    })
}

pub unsafe fn start() -> Result<(), PCWSTR> {
    if running() {
        return Ok(());
    }
    if external() {
        return Err(w!("Exit the existing TranslucentTB instance first."));
    }
    let missing = w!("Extract the complete Windows 11 ZIP to a new folder. The portable app or its Clear settings are missing or changed.");
    let dir = folder().ok_or(missing)?;
    let settings = std::fs::read(dir.join("settings.json")).map_err(|_| missing)?;
    if settings != include_bytes!("../packaging/settings.json") {
        return Err(missing);
    }
    let child = Command::new(dir.join("TranslucentTB.exe"))
        .current_dir(dir)
        .spawn()
        .map_err(|_| missing)?;
    CHILD.set(Some(child));
    Ok(())
}

pub unsafe fn stop() -> Result<(), PCWSTR> {
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut sent = false;
    while running() {
        if !sent {
            let hwnd = tray();
            let mut pid = 0;
            if !hwnd.is_null() {
                GetWindowThreadProcessId(hwnd, &mut pid);
                // Never close a separately started instance.
                if CHILD.with_borrow(|slot| slot.as_ref().map(Child::id)) == Some(pid) {
                    sent = PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0;
                }
            }
        }
        if Instant::now() >= deadline {
            return Err(w!("Exit TranslucentTB from its own tray icon, then retry."));
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Ok(())
}
