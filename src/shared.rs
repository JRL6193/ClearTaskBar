pub const TAP_ID: u128 = 0x445bc4d0_1d4a_4458_8081_aa2813e91193;
pub const LISTENER: windows_sys::core::PCWSTR = windows_sys::core::w!("ClearTaskBar.Xaml.04");
pub const CONTROLLER: windows_sys::core::PCWSTR = windows_sys::core::w!("ClearTaskBar.Tray");
pub const REFRESH: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 42;
pub const ACTIVE: windows_sys::core::PCWSTR = windows_sys::core::w!("ClearTaskBar.Clear.04");

// Resolve WaitOnAddress and WakeByAddress* from the Windows synchronization
// import library before the older XAML bindings' aggregate import library.
#[cfg(target_env = "gnu")]
#[link(name = "synchronization")]
extern "system" {}
