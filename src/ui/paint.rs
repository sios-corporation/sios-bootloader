use super::*;

use crate::graphics::{Color, FONT_5X7, Point, Rect, Renderer, draw_glyphs};

use sios_moonrise::Layer;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Tile(pub Rect, pub Element);

impl Layer for Tile {
    fn bounds(&self) -> Rect {
        self.0
    }

    fn surface(&self) -> (Color, u32) {
        let style = self.1.style();

        (
            apply_opacity(style.background(), style.opacity()),
            style.border_radius(),
        )
    }

    fn empty(&self) -> bool {
        self.1.style().opacity() == 0 || (self.plain() && self.1.style().background().a == 0)
    }

    fn plain(&self) -> bool {
        !self.1.has_text() && self.1.style().border_width() == 0
    }

    fn paint(&self, renderer: &mut Renderer<'_, '_>) {
        let style = self.1.style();

        let fade = |color| apply_opacity(color, style.opacity());

        draw_border(
            renderer,
            self.0,
            style.border_width(),
            style.border_radius(),
            fade(style.border_color()),
        );

        if self.1.has_text() {
            let padding = style.padding().min(i32::MAX as u32) as i32;

            let origin = Point::new(
                self.0.x.saturating_add(padding),
                self.0.y.saturating_add(padding),
            );

            draw_glyphs(
                renderer,
                &FONT_5X7,
                origin,
                self.1.text(),
                fade(style.foreground()),
                style.font_scale(),
            );
        }
    }

    fn change(&self, old: &Self) -> Option<Rect> {
        let style = self.1.style();

        let previous = old.1.text();

        let current = self.1.text();

        if style != old.1.style() {
            return Some(self.0);
        }

        if previous == current {
            return None;
        }

        if !previous
            .bytes()
            .chain(current.bytes())
            .all(|c| (32..=126).contains(&c))
        {
            return Some(self.0);
        }

        let first = previous
            .bytes()
            .zip(current.bytes())
            .take_while(|(a, b)| a == b)
            .count();

        let mut end = previous.len().max(current.len());

        if previous.len() == current.len() {
            end -= previous
                .bytes()
                .rev()
                .zip(current.bytes().rev())
                .take_while(|(a, b)| a == b)
                .count();
        }

        let scale = style.font_scale().clamp(1, 16);

        let step = FONT_5X7.advance() * scale;

        let padding = style.padding().min(i32::MAX as u32) as i32;

        self.0.intersection(Rect::new(
            self.0
                .x
                .saturating_add(padding)
                .saturating_add((first as u32 * step) as i32),
            self.0.y.saturating_add(padding),
            (end - first) as u32 * step,
            FONT_5X7.height() * scale,
        ))
    }
}

fn apply_opacity(color: Color, opacity: u8) -> Color {
    let alpha = (u16::from(color.a) * u16::from(opacity) + 127) / 255;

    Color::rgba(color.r, color.g, color.b, alpha as u8)
}

fn draw_border(renderer: &mut Renderer<'_, '_>, rect: Rect, width: u32, radius: u32, color: Color) {
    if width == 0 || color.a == 0 || rect.is_empty() {
        return;
    }

    let min_dimension = rect.width.min(rect.height);

    let max_layers = min_dimension.saturating_add(1) / 2;

    let layers = width.min(max_layers);

    for inset in 0..layers {
        let offset = inset.min(i32::MAX as u32) as i32;

        let border_rect = Rect::new(
            rect.x.saturating_add(offset),
            rect.y.saturating_add(offset),
            rect.width.saturating_sub(inset.saturating_mul(2)),
            rect.height.saturating_sub(inset.saturating_mul(2)),
        );

        if border_rect.is_empty() {
            break;
        }

        let current_radius = radius.saturating_sub(inset);

        if radius > 0 {
            renderer.draw_rounded_rect(border_rect, current_radius, color);
        } else {
            renderer.draw_rect(border_rect, color);
        }
    }
}
