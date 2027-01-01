use crate::{
    graphics::Color,
    ui::{Dimension::Pixels, Style},
};

pub(super) const BACKGROUND: Color = Color::rgb(12, 9, 25);

const PANEL: Color = Color::rgb(31, 24, 44);

const PADDING: u32 = 24;
const GAP: u32 = 14;

const LIST_PADDING: u32 = 8;
const LIST_GAP: u32 = 6;

const BUTTON_HEIGHT: u32 = 56;

const TITLE: u32 = 34;
const SUBTITLE: u32 = 24;
const FOOTER: u32 = 18;

pub(super) fn rows(height: u32) -> usize {
    let fixed = PADDING * 2 + GAP * 3 + TITLE + SUBTITLE + FOOTER + LIST_PADDING * 2;

    (height.saturating_add(LIST_GAP).saturating_sub(fixed) / (BUTTON_HEIGHT + LIST_GAP)) as usize
}

pub(super) fn panel(style: Style) -> Style {
    style
        .with_background(PANEL)
        .with_padding(PADDING)
        .with_gap(GAP)
}

pub(super) fn list(style: Style) -> Style {
    style.with_padding(LIST_PADDING).with_gap(LIST_GAP)
}

pub(super) fn title(style: Style) -> Style {
    style.with_height(Pixels(TITLE)).with_font_scale(3)
}

pub(super) fn subtitle(style: Style) -> Style {
    style
        .with_height(Pixels(SUBTITLE))
        .with_foreground(Color::rgb(170, 155, 195))
}

pub(super) fn footer(style: Style) -> Style {
    style
        .with_height(Pixels(FOOTER))
        .with_foreground(Color::rgb(137, 124, 158))
}

pub(super) fn button(style: Style, selected: bool, text: &str, width: u32) -> Style {
    let available = width.saturating_sub(2 * (PADDING + LIST_PADDING + style.padding()));

    let scale = if text.chars().count() <= available as usize / 12 {
        2
    } else {
        1
    };

    let style = style
        .with_height(Pixels(BUTTON_HEIGHT))
        .with_font_scale(scale);

    if selected {
        style
            .with_background(Color::rgb(91, 61, 135))
            .with_foreground(Color::WHITE)
            .with_border(2, 12, Color::rgb(190, 150, 255))
    } else {
        style
            .with_background(Color::rgba(48, 36, 67, 145).blend_over(PANEL))
            .with_foreground(Color::WHITE.with_alpha(145))
            .with_border(1, 10, Color::rgba(130, 160, 210, 108))
    }
}
