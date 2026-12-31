# Lumi

![Lumi, a small blue penguin wearing a yellow scarf](assets/lumi/f0.png)

Lumi is a tiny penguin companion for Windows 11 (64-bit). Lumi waddles along the edge of your desktop, perks up when you click, and can keep you company during a focus session. Everything runs locally.

## Get started

1. Download the Windows x64 ZIP from [GitHub Releases](https://github.com/WinnyNathalie/lumi-desktop/releases) when a release is available. If the Releases page is empty, use the build instructions below or download the ZIP from a completed [Lumi Windows build](https://github.com/WinnyNathalie/lumi-desktop/actions/workflows/windows.yml) if you have access to its artifacts.
2. Extract the ZIP to a folder you want to keep. If Lumi is already running, right-click the tray icon and select **Exit** first.
3. Double-click `Lumi.exe`. Lumi is portable and runs from the folder you extracted.

## Spend time with Lumi

Click Lumi for a reaction, or drag Lumi to a new spot. Right-click Lumi or the icon near the Windows clock to open the menu.

| Menu | What it does |
| --- | --- |
| **Mode** | **Smart** takes occasional walks, **Stay Put** stays in place, **Taskbar** patrols the edge, and **Explore** takes longer walks. |
| **Preview** | Try an animation. **Sleep Until Clicked** puts Lumi to sleep until you click, pick Lumi up, or select another preview. |
| **Focus** | Start a 25-, 45-, or 60-minute session. Lumi types quietly and reminds you when the session ends. |
| **Music** | **Auto** reacts to supported Windows media sessions. **Manual** plays the music animation. Use **Tap Music Tempo** to set its simulated pace. |
| **Reduce Motion** | Simplifies animations and pauses roaming. |
| **Start with Windows** | Starts Lumi when you sign in to your Windows account. Select it again to switch it off. If you move the EXE, switch it off and back on from its new location. |

Use **Size** to adjust Lumi, **Monitor (Left to Right)** to switch screens, **Hide Lumi** to hide the penguin, and **Exit** to close the app.

## Build from source

On Windows, install Rust 1.88.0 and the Visual Studio Build Tools with the **Desktop development with C++** workload. In PowerShell, run this from the repository root:

```powershell
rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
rustup override set 1.88.0
./scripts/build.ps1
```

The script runs the checks and writes `dist/Lumi.exe` and `Lumi-Windows-x64.zip`. Third-party notices are in [THIRD-PARTY.txt](THIRD-PARTY.txt).
