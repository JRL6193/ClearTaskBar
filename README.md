# ClearTaskBar 0.3.0

Windows 11 x64 test bundle. The Rust tray controller starts the official
[TranslucentTB 2026.4 portable app](https://github.com/TranslucentTB/TranslucentTB/releases/tag/2026.4)
as a separate process for **Clear**. This mode uses its background styling
engine. The supplied profile requests zero background alpha, no border and
no overrides for maximized windows, Start, Search, Task View or battery saver.
Icon and clock opacity stay under Windows control.

## Test the bundle

1. Select **Restore and exit** in older ClearTaskBar versions. Exit any
   running TranslucentTB or other taskbar styling apps.
2. Extract the **whole ZIP** into a new folder. Keep the TranslucentTB-2026.4
   folder beside the unsigned controller. Run only **cleartaskbar.exe**.
3. Clear starts automatically. Two tray icons are expected. Hover to find
   ClearTaskBar and use that menu for mode changes. The second icon lets you
   exit TranslucentTB independently if the controller stops unexpectedly.
4. Compare Clear against **Windows default** over a detailed wallpaper.
   Try maximizing a window, opening Start and checking secondary displays.
   Verify that the background disappears and the icons remain fully visible.
5. Choose **Restore and exit**. Confirm both tray apps close. If the other
   icon remains, exit TranslucentTB there. Restart Windows Explorer from
   Task Manager if the taskbar does not recover.

**Taskbar check** reports process status, not visual success. The portable
release requires Windows 11 and the Microsoft.VCLibs.140.00 and
Microsoft.UI.Xaml.2.8 frameworks. Note any missing dependency message.
No startup entry is added. Settings in this bundle are fixed and separate
from Store installations.

## Native modes

Without the bundled folder, the Rust executable starts in **Clear (classic
Win32)**. This mode and Smoke use an undocumented window accent API which
can be obscured by XAML. Fade affects the entire bar including icons.
Switching away from bundled Clear asks the launched app to exit first.

## Build

Use stable Rust on Windows x64 with the MSVC C++ build tools. Run
`cargo test --locked` and `cargo build --release --locked`. To reproduce
the combined ZIP, download TranslucentTB-portable-x64.zip from the release
above, clone the upstream repository including tag 2026.4 into a sibling
folder named TranslucentTB, and run

```powershell
python packaging/bundle.py target/release/cleartaskbar.exe TranslucentTB-portable-x64.zip ../TranslucentTB ClearTaskBar-win11.zip
```

The packager checks the published download SHA-256 and matching source commit.
ClearTaskBar is MIT licensed. TranslucentTB is a separate GPLv3 program.
The combined ZIP includes its unchanged binaries, license and corresponding
source archive at commit 05bbdf57c8a185bfbb44e5f11457e45365994e82.
