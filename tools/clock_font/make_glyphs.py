"""Draws the clock face's letters from Outfit (OFL.txt) into src/engine/ui/src/clock_face/glyphs.rs.

    uv run --with pillow python tools/clock_font/make_glyphs.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).parent
OUT = HERE.parent.parent / 'src/engine/ui/src/clock_face/glyphs.rs'
PRINTABLE = ''.join(map(chr, range(0x20, 0x7f)))
FONTS = (
    ('TIME', 124, 300, '0123456789:-'),
    ('VALUE', 58, 300, PRINTABLE),
    ('LINE', 25, 400, PRINTABLE),
)


def font_of(size: int, weight: int) -> ImageFont.FreeTypeFont:
    font = ImageFont.truetype(str(HERE / 'Outfit.ttf'), size)
    font.set_variation_by_axes([weight])
    return font


def rust_char(letter: str) -> str:
    return "'" + ('\\' if letter in "'\\" else '') + letter + "'"


def rows_of(font: ImageFont.FreeTypeFont, letter: str, top: int, height: int) -> tuple[int, bytes]:
    width = round(font.getlength(letter))
    image = Image.new('1', (width, height), 0)
    draw = ImageDraw.Draw(image)
    draw.fontmode = '1'
    draw.text((0, -top), letter, font=font, fill=1, anchor='la')
    return width, image.tobytes()


def main() -> None:
    lines = ['//! Drawn by `tools/clock_font/make_glyphs.py` from Outfit, under the SIL Open Font License.', '',
             'use super::{Glyph, Letters};', '']
    for name, size, weight, letters in FONTS:
        font = font_of(size, weight)
        boxes = [font.getbbox(letter, anchor='la') for letter in letters if letter.strip()]
        top, bottom = min(b[1] for b in boxes), max(b[3] for b in boxes)
        height = bottom - top
        lines += ['#[rustfmt::skip]', f'pub const {name}: Letters = Letters {{', f'    height: {height},', '    glyphs: &[']
        for letter in letters:
            width, data = rows_of(font, letter, top, height)
            body = ', '.join(f'0x{byte:02x}' for byte in data)
            lines.append(f'        Glyph {{ letter: {rust_char(letter)}, width: {width}, rows: &[{body}] }},')
        lines += ['    ],', '};', '']
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_text('\n'.join(lines).rstrip() + '\n')


if __name__ == '__main__':
    main()
