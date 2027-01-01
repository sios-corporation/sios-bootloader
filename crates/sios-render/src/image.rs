use super::{Color, Rect, Renderer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    ZeroDimensions,
    SizeOverflow,
    BufferTooSmall,
}

#[derive(Debug, Clone, Copy)]
pub struct Image<'pixels> {
    width: u32,
    height: u32,

    pixels: &'pixels [Color],
}

impl<'pixels> Image<'pixels> {
    pub fn new(width: u32, height: u32, pixels: &'pixels [Color]) -> Result<Self, ImageError> {
        if width == 0 || height == 0 {
            return Err(ImageError::ZeroDimensions);
        }

        let required_pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or(ImageError::SizeOverflow)?;

        if pixels.len() < required_pixels {
            return Err(ImageError::BufferTooSmall);
        }

        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let index = (y as usize)
            .checked_mul(self.width as usize)?
            .checked_add(x as usize)?;

        self.pixels.get(index).copied()
    }

    pub fn draw(&self, renderer: &mut Renderer, x: i32, y: i32) {
        self.draw_scaled(renderer, Rect::new(x, y, self.width, self.height));
    }

    pub fn draw_scaled(&self, renderer: &mut Renderer, destination: Rect) {
        if destination.is_empty() {
            return;
        }

        let width = u64::from(self.width);

        let out = u64::from(destination.width);

        let whole = width / out;

        let fraction = width % out;

        renderer.raster_rows(destination, |x, y, row| {
            let dy = (y as i64 - i64::from(destination.y)) as u64;

            let sy = dy * u64::from(self.height) / u64::from(destination.height);

            let start = sy as usize * self.width as usize;

            let source = &self.pixels[start..start + self.width as usize];

            let dx = (x as i64 - i64::from(destination.x)) as u64;

            if width == out {
                for (dst, &src) in row.iter_mut().zip(&source[dx as usize..]) {
                    super::framebuffer::blend(dst, src);
                }

                return;
            }

            let mut sx = dx * width / out;

            let mut phase = dx * width % out;

            for dst in row {
                super::framebuffer::blend(dst, source[sx as usize]);

                sx += whole;

                phase += fraction;

                if phase >= out {
                    phase -= out;
                    sx += 1;
                }
            }
        });
    }
}
