# Exclusions: where mouse gestures are disabled

**English** · [Русский](EXCLUSIONS.ru.md)

## How it works

Gestures work in every program except the excluded ones. When you press the right button, both the **window under the cursor and the active window** are checked. If either program is on the list, the right button behaves as usual, including dragging.

## Add a program

1. Start the program.
2. Open Task Manager (`Ctrl+Shift+Esc`).
3. On the **Details** tab, find the process name, for example `Photoshop.exe`.
4. Open `gestures.txt` next to `kuku-mouse-gestures.exe`.
5. Add one line per program:

   ```text
   exclude = Photoshop.exe
   ```

6. Save the file, click the tray icon and choose **Reload settings**.

## Rules

| Rule | Example |
|---|---|
| Use the process name without a folder path | `exclude = blender.exe` |
| Letter case does not matter | `Blender.exe` equals `blender.exe` |
| Write spaces as they are, quotes are not needed | `exclude = Adobe Premiere Pro.exe` |
| `*` stands for any part of the name, such as a version | `exclude = Cubase*.exe` |
| `#` at the start of a line disables it | `# exclude = krita.exe` |

## Ready-made list

This list is already in the `gestures.txt` the program creates: remove the `#` before the programs you need.

The process names were not checked against installed programs and may differ between versions, so compare them with Task Manager.

```text
# --- Graphics ---
# exclude = Photoshop.exe                # Adobe Photoshop
# exclude = Illustrator.exe              # Adobe Illustrator
# exclude = CorelDRW.exe                 # CorelDRAW
# exclude = krita.exe                    # Krita
# exclude = gimp*.exe                    # GIMP
# exclude = CLIPStudioPaint.exe          # Clip Studio Paint

# --- 3D and CAD ---
# exclude = blender.exe                  # Blender
# exclude = 3dsmax.exe                   # 3ds Max
# exclude = maya.exe                     # Maya
# exclude = acad.exe                     # AutoCAD

# --- Video ---
# exclude = Adobe Premiere Pro.exe       # Premiere Pro
# exclude = AfterFX.exe                  # After Effects
# exclude = Resolve.exe                  # DaVinci Resolve

# --- Music ---
# exclude = FL64.exe                     # FL Studio
# exclude = Ableton Live*.exe            # Ableton Live
# exclude = Cubase*.exe                  # Cubase
# exclude = reaper.exe                   # REAPER

# --- Remote desktop and virtual machines ---
# exclude = mstsc.exe                    # Remote Desktop Connection
# exclude = VirtualBoxVM.exe             # VirtualBox
# exclude = vmware.exe                   # VMware
```

## Other candidates

- **Games:** add the process name of each game.
- **Browsers with their own gestures** (Vivaldi, Opera): exclude the browser or turn its gestures off, so the two do not interfere.
