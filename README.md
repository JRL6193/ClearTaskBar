# ClearTaskBar 0.4.0

Experimental Windows 11 x64 taskbar styling in Rust. One tray app controls
a Rust XAML extension. No other styling app, setup program or startup entry
is required.

## Run

1. Choose **Restore and exit** in the previous version and close any other
   taskbar customization utilities. If testing after v0.3, also check that
   TranslucentTB has exited. Restart Windows Explorer if its previous XAML
   diagnostics session is still active.
2. Extract the complete ZIP into a fresh local folder. Keep
   `cleartaskbar_xaml.dll` beside `cleartaskbar.exe`. Run only the EXE
   as your normal user. Both files are unsigned test binaries.
3. **Clear (Windows 11 XAML)** starts automatically. It targets the background
   and top border while leaving icons, the clock and Start at normal opacity.
   Use the ClearTaskBar tray icon, possibly under the hidden icons arrow.
4. Choose **Windows default** to restore styling, or **Restore and exit**
   to close the tray app too.

## What runs inside Explorer

The controller uses Microsoft's InitializeXamlDiagnosticsEx API for the
current shell's taskbar. Windows loads the Rust DLL inside Windows Explorer.
It observes XAML changes and sets opacity to zero only for BackgroundFill
and BackgroundStroke rectangles under TaskbarFrame. It keeps weak references
on the owning UI thread and saves each local opacity value for restoration.
While Clear is active a timer checks for a lost controller every 1.5 seconds.

The extension can stay loaded in Explorer after styling stops. Bugs in
the extension could affect Explorer. To unload it, recover from a stuck
effect or unlock the DLL before updating, exit ClearTaskBar and restart
**Windows Explorer** from Task Manager (Ctrl+Shift+Esc). Save any file
operations first.

## Check a Windows build

Open **Taskbar check**. A positive transparent background fill count means
the extension found at least one fill and the opacity call succeeded.
It cannot verify the final pixels. The diagnostics HRESULT refers to
session startup only. If no fill is confirmed after seven seconds, Clear
switches off. Windows builds can change the XAML tree or block diagnostics.
Record the check results and the OS build from `winver` if this happens.

Compare Clear and Windows default over a bright wallpaper. Check each
monitor, maximize a window, open Start, and confirm the icons stay readable
and clickable. Test switching modes, restarting Explorer and exiting.
The controller requests Clear again when Explorer recreates its tray.

Classic Clear and Smoke use a Win32 accent that some XAML taskbars obscure.
Fade explicitly changes opacity for the whole bar, including icons.

## Build

Install stable Rust and the Visual Studio C++ build tools for the x64 MSVC
target. Run from the repository root on Windows x64

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\cleartaskbar.exe
```

Distribute both files from target/release together. The DLL uses the
windows 0.36 bindings for Windows.UI.Xaml. The controller and tray use
windows-sys. The unit tests cover target selection, menu IDs and classic
accent values. Windows shell integration requires a live desktop.
