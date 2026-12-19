# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools==4.60.1"]
# ///
"""Makes the fonts beside this file again: run `uv run assets/fonts/subset.py` after
changing a text in assets/locales. A whole font has 9 to 26 MB, and each of these only the
characters that its languages use. The test of the glyphs tells when one is missing."""

import hashlib
import pathlib
import urllib.request

from fontTools import subset
from fontTools.ttLib import TTFont

HERE = pathlib.Path(__file__).parent
LOCALES = HERE.parent / "locales"
# Kept for the next time, where git does not look.
DOWNLOADS = HERE.parent.parent / "target" / "fonts"

LATIN = "".join(map(chr, [*range(0x20, 0x7F), *range(0xA0, 0x180)])) + "‘’“”„–—…·•"

# File, the languages it serves, what else it needs, where it comes from, and its SHA-256.
FONTS = [
    (
        "traditional",
        ["en", "es", "de", "fr", "pt-BR", "ru", "zh-TW"],
        LATIN + "萬億兆京",
        "https://github.com/lxgw/LxgwWenkaiTC/releases/download/v1.530/LXGWWenKaiTC-Regular.ttf",
        "6662480a3f95b4a90c80b189c679617a48adce3a505118a6af63ce5a482b83fa",
    ),
    (
        "japanese",
        ["ja"],
        LATIN + "万億兆京",
        "https://raw.githubusercontent.com/fontworks-fonts/Klee/8b0532731b63ad8a445ca341d8d7d941079b83ab/fonts/ttf/KleeOne-Regular.ttf",
        "74cb0a6523cc22b221ceaa7b78b56cea66512ec14b4145fd0102ffe27c30d084",
    ),
    (
        "simplified",
        ["zh-CN", "ko"],
        LATIN + "万亿兆京만억조경",
        "https://github.com/lxgw/LxgwWenkaiGB/releases/download/v1.530/LXGWWenKaiGB-Regular.ttf",
        "5561d48097d92e5ab99fe7b1459d381bbcdff533bfc479207b089c6860c3990e",
    ),
]


def download(url: str, sha256: str) -> pathlib.Path:
    path = DOWNLOADS / url.rsplit("/", 1)[1]
    if not path.exists():
        DOWNLOADS.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(url) as answer:
            path.write_bytes(answer.read())
    found = hashlib.sha256(path.read_bytes()).hexdigest()
    if found != sha256:
        raise SystemExit(f"{path} is not the font it should be: {found}")
    return path


for name, languages, also, url, sha256 in FONTS:
    font = TTFont(download(url, sha256), recalcTimestamp=False)
    texts = "".join((LOCALES / f"{tag}.ftl").read_text("utf-8") for tag in languages)
    options = subset.Options(hinting=False, name_IDs=[0, 13, 14], notdef_outline=True)
    maker = subset.Subsetter(options)
    maker.populate(text=(texts + also).replace("\n", ""))
    maker.subset(font)
    # A changed font may not go by the name that its makers reserve.
    family = f"Eternal Sleep {name.capitalize()}"
    for number, value in {1: family, 2: "Regular", 3: family, 4: family, 6: family.replace(" ", "")}.items():
        font["name"].setName(value, number, 3, 1, 0x409)
    font.save(HERE / f"{name}.ttf")
    print(f"{name}.ttf: {len(font.getBestCmap())} characters, {(HERE / f'{name}.ttf').stat().st_size} bytes")
