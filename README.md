# ClearTaskBar

A Rust tray app for testing transparent taskbar backgrounds on Windows x64.
It targets the background so that icons, the clock and Start stay readable.

**Compatibility is experimental.** This build calls the undocumented
`SetWindowCompositionAttribute` export on primary and secondary Explorer
taskbars. It works best as a test of classic taskbars. Recent Windows 11
builds can draw a separate XAML background that stays visible even when
Windows accepts the request. This version has no XAML backend.

## Try it

1. Close other taskbar styling apps. Extract the ZIP and run
   `cleartaskbar.exe` as a regular user. The test build is unsigned.
2. ClearTaskBar requests **Clear** immediately. Click its generic application
   icon in the system tray (check the hidden icons arrow). Hover to find
   the ClearTaskBar tooltip.
3. Compare **Smoke** (50% black), **Clear** and **Windows default** over
   a bright wallpaper. A check mark means the API accepted the mode. Selecting
   it again reapplies it if Explorer repaints the background.
4. Choose **Restore and exit** to disable the override and ask Explorer to
   redraw. If the app crashes or styling remains, open Task Manager with
   Ctrl+Shift+Esc, select Windows Explorer and choose Restart.

There is no installer, startup entry or saved configuration. The app waits
for window messages and retries the selected effect after display changes
and Explorer's TaskbarCreated broadcast.

## Windows test checklist

Record the OS build from `winver`, whether Windows transparency effects
are enabled, and the number of displays. Check each screen after switching
modes, opening Start, maximizing a window and restarting Explorer. Verify
that the tray icon returns, the taskbar stays clickable and exiting restores
the theme. Report any warning text or a successful request with no visible
change.

## Build on Windows

Install stable Rust with the x64 MSVC toolchain and Visual Studio Build
Tools with Desktop development with C++. From the repository root run

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\cleartaskbar.exe
```

Unit tests cover the requested accent values and menu IDs. Visual effects
and shell recovery require a Windows desktop.

## If Clear and Smoke look identical

Open **Taskbar check** and note the number of composition bridges and your
Windows build (Win+R, then `winver`). A bridge is a clue that Explorer draws
XAML over the window accent. API success alone cannot verify visible changes.

**Fade entire bar** is an optional test using a layered window at 65% opacity.
This also fades icons and text. It skips taskbars already using another layered
effect and can fail on some Windows versions. Choose **Windows default** to
undo it. Test with other styling utilities closed.

For background-only transparency on a modern Windows 11 taskbar, a separate
option is the [SimplyTransparent theme](https://github.com/ramensoftware/windows-11-taskbar-styling-guide/tree/main/Themes/SimplyTransparent)
in Windhawk's Windows 11 Taskbar Styler. Exit ClearTaskBar before testing it.
ClearTaskBar does not install or manage Windhawk.
