<p align="center"><img src="assets/icon.png" width="96" alt=""></p>

<h1 align="center">Kuku Mouse Gestures</h1>

<p align="center">Lightweight mouse gestures for Windows, written in Rust.<br>
<b>English</b> · <a href="README.ru.md">Русский</a></p>

Hold the **right mouse button**, draw a shape, release. A normal right click works as usual.

- Draws a thin blue line while you gesture
- Lives in the notification area, with no main window
- Gestures and exclusions are set in a plain text file
- Pauses in full-screen programs (can be turned off)
- Optional start with Windows (off by default)
- Interface in English or Russian, following the Windows language
- Makes no network connections

## Download and run

1. Download the ZIP from [Releases](https://github.com/ohdgg/kuku-mouse-gestures/releases/latest).
2. Unpack it into a permanent folder that you can write to, for example `C:\Tools\KukuMouseGestures`.
3. Run `kuku-mouse-gestures.exe`. An icon appears near the clock (it may be hidden under the `^` arrow).

The program is not code-signed, so Windows SmartScreen may warn you. Choose **More info → Run anyway** if you trust the download.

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

- turn **Pause in full screen** on or off (this includes a browser in F11 mode and full-screen video);
- turn **Start with Windows** on or off;
- open or reload the settings;
- exit.

## Settings

`gestures.txt` is created next to the program on first start. After editing it, choose **Reload settings**.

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
- **`exclude`:** a process name. See [Exclusions](docs/EXCLUSIONS.md).

## Limitations

- Dragging with the right button does not work in programs that are not excluded.
- Gestures do not work in windows running as administrator unless the program runs as administrator too.
- Key remapping tools (such as AutoHotkey) may change the keys the program sends. Change the key combination in `gestures.txt` if that happens.

## Uninstall

Turn off **Start with Windows**, choose **Exit**, and delete the folder. If you changed the full-screen pause switch, it stays in the registry under `HKEY_CURRENT_USER\Software\KukuMouseGestures`; you can delete that key.

## Build from source

Install [Rust](https://www.rust-lang.org/tools/install) (1.85 or newer) with the MSVC tools, then run:

```powershell
cargo test
cargo build --release
```

The program is written to `target\release\kuku-mouse-gestures.exe`.

## License

[MIT](LICENSE) © 2026 ohdgg
