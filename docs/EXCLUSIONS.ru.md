# Исключения: где жесты мыши не работают

[English](EXCLUSIONS.md) · **Русский**

## Как это работает

Жесты работают во всех программах, кроме перечисленных в исключениях. В момент нажатия правой кнопки проверяются **окно под курсором и активное окно**. Если хотя бы одна из этих программ есть в списке, правая кнопка ведёт себя как обычно, включая перетаскивание.

## Как добавить программу в исключения

1. Запустите нужную программу.
2. Откройте диспетчер задач (`Ctrl+Shift+Esc`).
3. Перейдите на вкладку **«Подробности»** и найдите имя процесса, например `Photoshop.exe`.
4. Откройте файл `gestures.txt`, который лежит рядом с `kuku-mouse-gestures.exe`.
5. Добавьте строку: одна программа на строку.

   ```text
   exclude = Photoshop.exe
   ```

6. Сохраните файл, щёлкните по значку программы возле часов и выберите **«Перечитать настройки»**.

## Правила записи

| Правило | Пример |
|---|---|
| Указывается имя процесса, без пути к папке | `exclude = blender.exe` |
| Регистр букв не важен | `Blender.exe` и `blender.exe` равнозначны |
| Пробелы в имени пишутся как есть, без кавычек | `exclude = Adobe Premiere Pro.exe` |
| `*` заменяет любую часть имени, например версию | `exclude = Cubase*.exe` |
| `#` в начале строки отключает её | `# exclude = krita.exe` |

## Готовый список

Этот список уже есть в файле `gestures.txt`, который создаёт программа: уберите `#` перед нужными программами.

Имена процессов приведены по памяти и не проверялись на установленных программах. Они могут отличаться в разных версиях, поэтому сверьте их в диспетчере задач.

```text
# --- Графика ---
# exclude = Photoshop.exe                # Adobe Photoshop
# exclude = Illustrator.exe              # Adobe Illustrator
# exclude = CorelDRW.exe                 # CorelDRAW
# exclude = krita.exe                    # Krita
# exclude = gimp*.exe                    # GIMP
# exclude = CLIPStudioPaint.exe          # Clip Studio Paint

# --- 3D и CAD ---
# exclude = blender.exe                  # Blender
# exclude = 3dsmax.exe                   # 3ds Max
# exclude = maya.exe                     # Maya
# exclude = acad.exe                     # AutoCAD

# --- Видео ---
# exclude = Adobe Premiere Pro.exe       # Premiere Pro
# exclude = AfterFX.exe                  # After Effects
# exclude = Resolve.exe                  # DaVinci Resolve

# --- Музыка ---
# exclude = FL64.exe                     # FL Studio
# exclude = Ableton Live*.exe            # Ableton Live
# exclude = Cubase*.exe                  # Cubase
# exclude = reaper.exe                   # REAPER

# --- Удалённый доступ и виртуальные машины ---
# exclude = mstsc.exe                    # Подключение к удалённому рабочему столу
# exclude = VirtualBoxVM.exe             # VirtualBox
# exclude = vmware.exe                   # VMware
```

## Что ещё можно исключить

- **Игры:** добавляйте имя процесса каждой игры.
- **Браузеры с собственными жестами** (Vivaldi, Opera): исключите браузер или отключите жесты в его настройках, чтобы они не мешали друг другу.
