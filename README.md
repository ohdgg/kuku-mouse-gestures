<p align="center"><img src="assets/icon.png" width="96" alt=""></p>

<h1 align="center">Kuku Mouse Gestures</h1>

<p align="center">Lightweight mouse gestures for Windows, written in Rust.<br>
<b>English</b> · <a href="README.ru.md">Русский</a></p>

Kuku Mouse Gestures is a tiny utility for Windows 11/10 that turns mouse movements into quick commands—both in your browser and across the system. **Hold down the right mouse button**, draw a shape, and open or close tabs, go back in File Explorer and on web pages, or scroll pages and folders straight to the top or bottom in a single stroke. Lightweight, runs in the background without bogging down your system, and leaves regular right-clicking working as usual.

- Thin blue trail while drawing

- Gestures and exclusions configured via a text file

- Auto-pause in fullscreen apps (can be disabled)

- Optional startup with Windows (off by default)

- Russian or English UI based on your Windows language

- Makes no network connections

## Download and run

1. Download the ZIP from [Releases](https://github.com/ohdgg/kuku-mouse-gestures/releases/latest).
2. Unpack the archive.
3. Run `kuku-mouse-gestures.exe`. An icon will appear in the Windows tray.

The app isn't code-signed, so Windows SmartScreen may show a warning—click **More info** and then **Run anyway**.

## Default gestures

| Gesture | Action | Keys sent |
|---|---|---|
| ↑ | Scroll to the top | `Ctrl+Home` |
| ↓ | Scroll to the bottom | `Ctrl+End` |
| ← | Back | Browser Back |
| → | Forward | Browser Forward |
| ↓ → | Close tab | `Ctrl+W` |
| ↑ → | New tab | `Ctrl+T` |
| → ↑ | New window | `Ctrl+N` |

Commands go to the **active window**.

## Tray menu

Click the icon to:

- turn **Pause in full screen** on or off;
- turn **Start with Windows** on or off;
- open or reload the settings;
- exit.

## Settings

gestures.txt is created next to the app on first launch. After editing it, select **Reload config**. You can change the hotkey. Example configuration:

```text
# gesture = action
D  = keys ctrl+end
DL = keys ctrl+shift+t     # reopen a closed tab
UD = scroll down 5         # five notches of the mouse wheel

# programs where gestures are disabled
exclude = blender.exe
```

- **Gesture:** a sequence of `U` (up), `D` (down), `L` (left), `R` (right), without the same direction twice in a row.
- **`keys`:** keys joined with `+`. Available: `ctrl`, `shift`, `alt`, `ralt`, `win`, letters, digits, `f1`–`f12`, `enter`, `esc`, `tab`, `space`, `backspace`, `delete`, `home`, `end`, `pageup`, `pagedown`, `left`, `up`, `right`, `down`, `browserback`, `browserforward`.
- **`scroll up N` / `scroll down N`:** N from 1 to 100. The wheel acts on the window Windows chooses for it, usually the one under the cursor.
- **`exclude`:** Specify the name of the process to exclude. Popular processes in this section [Exclusions](docs/EXCLUSIONS.md).

## Limitations

- Gestures do not work in windows running as administrator unless the program runs as administrator too.
- Key remapping tools (such as AutoHotkey) may change the keys the program sends. Change the key combination in `gestures.txt` if that happens.

## Uninstall

Turn off **Start with Windows**, choose **Exit**, and delete the folder. If you changed the full-screen pause switch, it stays in the registry under `HKEY_CURRENT_USER\Software\KukuMouseGestures`; you can delete that key.

## Read more

Find out more at datamvp.top

## License

[MIT](LICENSE) © 2026 ohdgg
