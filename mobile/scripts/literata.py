"""literata.py: cuts the phone's Literata out of the variable one the Mac draws with.

The Mac's Literata has an optical size and thins its large letters by itself. iOS takes one file for each face, so the two sizes
the screens need are cut here: 18 for what is read, 30 for the titles. The files are committed; run this only to cut them again,
with fonttools and brotli in a Python environment of their own:

    python3 -m venv /tmp/fonts && /tmp/fonts/bin/pip install fonttools==4.69.1 brotli==1.2.1
    /tmp/fonts/bin/python scripts/literata.py
"""

import tempfile
from pathlib import Path

from fontTools.merge import Merger, Options
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parent.parent
FILES = ROOT / "node_modules/@fontsource-variable/literata/files"
OUT = ROOT / "assets/fonts"
SUBSETS = ("latin", "latin-ext", "vietnamese", "greek", "greek-ext", "cyrillic", "cyrillic-ext")
# The name the app registers, the optical size, the weight and the style.
FACES = (
    ("Literata18_400Regular", 18, 400, "normal"),
    ("Literata18_500Medium", 18, 500, "normal"),
    ("Literata18_600SemiBold", 18, 600, "normal"),
    ("Literata18_400Regular_Italic", 18, 400, "italic"),
    ("Literata18_500Medium_Italic", 18, 500, "italic"),
    ("Literata30_500Medium", 30, 500, "normal"),
)


def cut(subset: str, size: int, weight: int, style: str, folder: Path) -> Path:
    font = TTFont(FILES / f"literata-{subset}-opsz-{style}.woff2")
    font = instantiateVariableFont(font, {"opsz": size, "wght": weight})
    font.flavor = None
    path = folder / f"{subset}.ttf"
    font.save(path)
    return path


def named(font: TTFont, name: str, weight: int, style: str) -> None:
    family, _, face = name.partition("_")
    for record in list(font["name"].names):
        if record.nameID in (1, 2, 3, 4, 6, 16, 17, 21, 22, 25):
            font["name"].names.remove(record)
    for name_id, value in ((1, name), (2, "Regular"), (3, name), (4, name), (6, name), (16, family), (17, face)):
        font["name"].setName(value, name_id, 3, 1, 0x409)
    font["OS/2"].usWeightClass = weight
    font["head"].macStyle = 2 if style == "italic" else 0


for name, size, weight, style in FACES:
    with tempfile.TemporaryDirectory() as folder:
        cuts = [cut(subset, size, weight, style, Path(folder)) for subset in SUBSETS]
        merged = Merger(options=Options(drop_tables=["STAT", "DSIG"])).merge([str(path) for path in cuts])
        named(merged, name, weight, style)
        merged.save(OUT / f"{name}.ttf")
        print(name, len(merged.getBestCmap()), "characters")
