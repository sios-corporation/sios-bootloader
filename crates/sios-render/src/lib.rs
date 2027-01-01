#![no_std]

extern crate alloc;

mod color;
mod font;
mod framebuffer;
mod gop;
mod image;
mod renderer;
mod text;

pub mod uga;

pub use uefi::{Status, proto::console::gop::BltPixel};

pub use color::Color;

pub use framebuffer::{Blit, FrameBuffer};

pub use renderer::{Point, Rect, Renderer};

pub use font::{BitmapFont, FONT_5X7};

pub use text::{TextMetrics, draw_glyphs, draw_text, measure_text};

pub use image::{Image, ImageError};
