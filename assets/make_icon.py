"""Рисует значок: указатель мыши в конце синей линии жеста. Нужен Pillow."""
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
BLUE = (30, 120, 255, 255)
WHITE = (255, 255, 255, 255)
DARK = (24, 32, 48, 255)

image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
draw = ImageDraw.Draw(image)

# Линия жеста: вниз и вправо, с круглыми концами.
trail = [(150, 110), (150, 470), (480, 470)]
width = 130
draw.line(trail, fill=BLUE, width=width, joint="curve")
for x, y in trail:
    r = width // 2
    draw.ellipse((x - r, y - r, x + r, y + r), fill=BLUE)

# Указатель: остриё в конце линии.
shape = [(0, 0), (0, 1.00), (0.23, 0.79), (0.40, 1.17), (0.60, 1.08), (0.43, 0.71), (0.74, 0.71)]
tip, scale = (450, 380), 520
arrow = [(tip[0] + x * scale, tip[1] + y * scale) for x, y in shape]
closed = arrow + arrow[:2]
draw.line(closed, fill=DARK, width=84, joint="curve")
draw.polygon(arrow, fill=WHITE)
draw.line(closed, fill=DARK, width=36, joint="curve")

folder = Path(__file__).parent
image.resize((256, 256), Image.LANCZOS).save(folder / "icon.png")
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
frames = [image.resize((s, s), Image.LANCZOS) for s in sizes]
frames[-1].save(folder / "icon.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
