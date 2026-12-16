use crate::shared::*;
use std::{
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed},
};
use windows_sys::{
    core::{s, w, GUID, PCWSTR},
    Win32::{Foundation::*, System::LibraryLoader::*, UI::WindowsAndMessaging::*},
};

static STATUS: AtomicI32 = AtomicI32::new(0);
static CONNECTING: AtomicBool = AtomicBool::new(false);

unsafe fn owner(hwnd: HWND) -> u32 {
    let mut id = 0;
    if !hwnd.is_null() {
        GetWindowThreadProcessId(hwnd, &mut id);
    }
    id
}

unsafe fn shell() -> Option<u32> {
    let pid = owner(GetShellWindow());
    (pid != 0 && owner(FindWindowW(w!("Shell_TrayWnd"), null())) == pid).then_some(pid)
}

unsafe fn listeners(pid: u32, notify: bool) -> (usize, isize) {
    let mut counts = (0, 0);
    let mut window = null_mut();
    loop {
        window = FindWindowExW(HWND_MESSAGE, window, LISTENER, null());
        if window.is_null() {
            break;
        }
        if owner(window) == pid {
            counts.0 += 1;
            counts.1 += GetWindowLongPtrW(window, GWLP_USERDATA);
            if notify {
                PostMessageW(window, REFRESH, 0, 0);
            }
        }
    }
    counts
}

pub unsafe fn stop(hwnd: HWND) {
    RemovePropW(hwnd, ACTIVE);
    if let Some(pid) = shell() {
        listeners(pid, true);
    }
}

pub unsafe fn count() -> isize {
    shell().map_or(0, |pid| listeners(pid, false).1)
}

pub unsafe fn report() -> String {
    let (threads, changed) = shell().map_or((0, 0), |pid| listeners(pid, false));
    format!(
        "XAML listeners: {threads}\nTransparent background fills: {changed}\nDiagnostics HRESULT: 0x{:08X}",
        STATUS.load(Relaxed)
    )
}

pub unsafe fn start(hwnd: HWND) -> Result<(), PCWSTR> {
    let pid = shell().ok_or(w!(
        "The Windows shell taskbar isn't ready. Retry Clear after Explorer starts."
    ))?;
    let missing =
        w!("Keep cleartaskbar_xaml.dll next to cleartaskbar.exe. Extract the entire ZIP.");
    let path = std::env::current_exe()
        .map_err(|_| missing)?
        .with_file_name("cleartaskbar_xaml.dll");
    if !path.is_file() {
        return Err(missing);
    }
    if SetPropW(hwnd, ACTIVE, hwnd) == 0 {
        return Err(w!("Could not enable Clear."));
    }
    if listeners(pid, true).0 > 0 || CONNECTING.swap(true, Relaxed) {
        return Ok(());
    }
    let controller = hwnd as usize;
    let worker = std::thread::Builder::new().spawn(move || {
        let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        // Only attach to the current shell's primary taskbar. XAML caches
        // session initialization on the calling thread, so isolate retries.
        for index in 1..=12 {
            if shell() != Some(pid)
                || GetPropW(controller as HWND, ACTIVE).is_null()
                || listeners(pid, false).0 > 0
            {
                break;
            }
            let filename = path.clone();
            let Ok(attempt) = std::thread::Builder::new().spawn(move || {
                let endpoint: Vec<_> = format!("VisualDiagConnection{index}")
                    .encode_utf16()
                    .chain([0])
                    .collect();
                initialize(endpoint.as_ptr(), pid, filename.as_ptr())
            }) else {
                break;
            };
            let Ok(code) = attempt.join() else {
                break;
            };
            STATUS.store(code, Relaxed);
            if code == 0 {
                break;
            }
        }
        CONNECTING.store(false, Relaxed);
    });
    if worker.is_err() {
        CONNECTING.store(false, Relaxed);
        stop(hwnd);
        return Err(w!("Could not start the taskbar diagnostics thread."));
    }
    Ok(())
}

// Resolve the documented entry point from the OS XAML implementation.
// A missing export must not prevent startup of the classic tray controls.
unsafe fn initialize(endpoint: PCWSTR, pid: u32, filename: PCWSTR) -> i32 {
    type Initialize = unsafe extern "system" fn(PCWSTR, u32, PCWSTR, PCWSTR, GUID, PCWSTR) -> i32;
    static API: std::sync::OnceLock<Option<Initialize>> = std::sync::OnceLock::new();
    let api = API.get_or_init(|| {
        let module = LoadLibraryExW(
            w!("Windows.UI.Xaml.dll"),
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if module.is_null() {
            return None;
        }
        std::mem::transmute::<_, Option<Initialize>>(GetProcAddress(
            module,
            s!("InitializeXamlDiagnosticsEx"),
        ))
    });
    match api {
        Some(init) => init(
            endpoint,
            pid,
            null(),
            filename,
            GUID::from_u128(TAP_ID),
            null(),
        ),
        None => 0x8007007eu32 as i32,
    }
}
