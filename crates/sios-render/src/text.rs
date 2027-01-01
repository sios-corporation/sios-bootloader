use super::{BitmapFont, Color, Point, Rect, Renderer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextMetrics {
    pub width: u32,
    pub height: u32,
    pub lines: u32,
}

pub fn measure_text(font: &BitmapFont, text: &str, scale: u32) -> TextMetrics {
    let scale = scale.clamp(1, 16);

    let advance = font.advance().saturating_mul(scale);
    let line_height = font.line_height().saturating_mul(scale);

    let mut current_width = 0u32;
    let mut maximum_width = 0u32;
    let mut lines = 1u32;

    for character in text.chars() {
        match character {
            '\n' => {
                maximum_width = maximum_width.max(current_width);

                current_width = 0;
                lines = lines.saturating_add(1);
            }

            '\r' => {}

            '\t' => {
                current_width = current_width.saturating_add(advance.saturating_mul(4));
            }

            _ => {
                current_width = current_width.saturating_add(advance);
            }
        }
    }

    maximum_width = maximum_width.max(current_width);

    let height = font
        .height()
        .saturating_mul(scale)
        .saturating_add(line_height.saturating_mul(lines.saturating_sub(1)));

    TextMetrics {
        width: maximum_width,
        height,
        lines,
    }
}

pub fn draw_text(
    renderer: &mut Renderer,
    font: &BitmapFont,
    position: Point,
    text: &str,
    color: Color,
    scale: u32,
) -> TextMetrics {
    draw_glyphs(renderer, font, position, text, color, scale);

    measure_text(font, text, scale)
}

pub fn draw_glyphs(
    renderer: &mut Renderer,
    font: &BitmapFont,
    position: Point,
    text: &str,
    color: Color,
    scale: u32,
) {
    let scale = scale.clamp(1, 16);

    let scale_i32 = scale as i32;

    let mut cursor_x = position.x;
    let mut cursor_y = position.y;

    for character in text.chars() {
        match character {
            '\n' => {
                cursor_x = position.x;

                cursor_y =
                    cursor_y.saturating_add((font.line_height() as i32).saturating_mul(scale_i32));
            }

            '\r' => {}

            '\t' => {
                cursor_x = cursor_x.saturating_add(
                    (font.advance() as i32)
                        .saturating_mul(scale_i32)
                        .saturating_mul(4),
                );
            }

            character => {
                let origin = cursor_x;

                cursor_x = cursor_x.saturating_add((font.advance() * scale) as i32);

                if character == ' ' || color.a == 0 {
                    continue;
                }

                let area = Rect::new(
                    origin,
                    cursor_y,
                    font.width() * scale,
                    font.height() * scale,
                );

                if !renderer.intersects(area) {
                    continue;
                }

                let glyph = font.glyph(character);

                renderer.raster_rows(area, |x, y, row| {
                    let sy = (y as i64 - i64::from(cursor_y)) as u32 / scale;

                    let bits = glyph[sy as usize];

                    if bits == 0 {
                        return;
                    }

                    let offset = (x as i64 - i64::from(origin)) as u32;

                    let mut mask = 1u8 << (font.width() - 1 - offset / scale);

                    let mut remaining = scale - offset % scale;

                    for pixel in row {
                        if bits & mask != 0 {
                            super::framebuffer::blend(pixel, color);
                        }

                        remaining -= 1;

                        if remaining == 0 {
                            mask >>= 1;
                            remaining = scale;
                        }
                    }
                });
            }
        }
    }
}
