//! The large time, the values and the lines beside them, centred, in a proportional font.

mod glyphs;

use embedded_graphics::image::{Image, ImageRaw};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;

pub use glyphs::{LINE, TIME, VALUE};

pub struct Letters {
    pub height: u32,
    glyphs: &'static [Glyph],
}

/// Its rows are one bit per pixel, each row starting on a new byte.
struct Glyph {
    letter: char,
    width: u32,
    rows: &'static [u8],
}

impl Letters {
    pub fn width(&self, text: &str) -> u32 {
        self.glyphs_of(text).map(|glyph| glyph.width).sum()
    }

    pub fn has_all(&self, text: &str) -> bool {
        self.glyphs_of(text).count() == text.chars().count()
    }

    /// Letters that the font does not have are left out.
    pub fn draw_centred<D: DrawTarget<Color = BinaryColor>>(&self, target: &mut D, text: &str, centre: Point) {
        let mut left = centre.x - self.width(text) as i32 / 2;
        let top = centre.y - self.height as i32 / 2;
        for glyph in self.glyphs_of(text) {
            let rows = ImageRaw::<BinaryColor>::new(glyph.rows, glyph.width);
            let _ = Image::new(&rows, Point::new(left, top)).draw(target);
            left += glyph.width as i32;
        }
    }

    fn glyphs_of<'t>(&self, text: &'t str) -> impl Iterator<Item = &'static Glyph> + use<'t> {
        let glyphs = self.glyphs;
        text.chars().filter_map(move |letter| glyphs.iter().find(|glyph| glyph.letter == letter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_time_and_every_line_fits_the_visible_screen() {
        for minute in 0..24 * 60 {
            let time = format!("{:02}:{:02}", minute / 60, minute % 60);
            assert!(TIME.width(&time) < 382, "{time}");
        }
        assert!(LINE.width("08:00 WEDNESDAY") < 382);
    }

    #[test]
    fn a_letter_the_font_lacks_takes_no_room() {
        assert_eq!(LINE.width("A\u{e9}B"), LINE.width("AB"));
    }
}
