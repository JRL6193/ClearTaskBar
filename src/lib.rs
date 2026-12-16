//! Windows XAML diagnostics extension. All visual changes stay on the
//! XAML thread that reported the corresponding taskbar rectangle.
#[cfg(windows)]
#[expect(
    unused_must_use,
    reason = "windows-implement 0.36 drops Box::from_raw implicitly in generated Release"
)]
mod observer;
#[cfg(windows)]
mod shared;
#[cfg(windows)]
#[expect(
    unused_must_use,
    reason = "windows-implement 0.36 drops Box::from_raw implicitly in generated Release"
)]
mod site;
#[cfg(any(windows, test))]
mod targets;
