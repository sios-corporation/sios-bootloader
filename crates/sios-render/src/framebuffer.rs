use alloc::vec::Vec;

use uefi::{
    Result, Status,
    proto::console::gop::{BltPixel, GraphicsOutput},
};

use super::{Color, Rect};

pub trait Blit {
    fn __sios_blt(&mut self, pixels: &mut [BltPixel], pitch: usize, area: Rect) -> Result;
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Span(u16, u16);

impl Span {
    #[inline]
    fn union(self, other: Self) -> Self {
        Self(self.0.min(other.0), self.1.max(other.1))
    }

    #[inline]
    fn gap(self, other: Self) -> u16 {
        other.0.saturating_sub(self.1)
    }
}

#[derive(Clone, Copy, Default)]
struct Row(Span, Span);

impl Row {
    #[inline]
    fn add(&mut self, span: Span) {
        if self.0.1 == 0 {
            self.0 = span;
            return;
        }

        if self.0.0 <= span.0 && self.0.1 >= span.1 {
            return;
        }

        if self.1.1 == 0 {
            if span.0 > self.0.1 {
                self.1 = span;
            } else if span.1 < self.0.0 {
                self.1 = self.0;
                self.0 = span;
            } else {
                self.0 = self.0.union(span);
            }

            return;
        }

        let (a, b, c) = if span.0 < self.0.0 {
            (span, self.0, self.1)
        } else if span.0 < self.1.0 {
            (self.0, span, self.1)
        } else {
            (self.0, self.1, span)
        };

        *self = if a.gap(b) <= b.gap(c) {
            Self(a.union(b), c)
        } else {
            Self(a, b.union(c))
        };

        if self.0.1 >= self.1.0 {
            self.0 = self.0.union(self.1);
            self.1 = Span::default();
        }
    }
}

#[inline]
pub(super) fn __sios_fill(pixels: &mut [BltPixel], pixel: BltPixel) {
    if pixels.len() < 32 {
        pixels.fill(pixel);
        return;
    }

    let (pairs, tail) = pixels.as_chunks_mut::<2>();

    pairs.fill([pixel; 2]);
    tail.fill(pixel);
}

pub struct FrameBuffer<'a> {
    output: &'a mut dyn Blit,

    pixels: Vec<BltPixel>,

    dirty: Vec<Row>,

    rows: core::ops::Range<usize>,

    width: usize,
    height: usize,
}

impl<'a> FrameBuffer<'a> {
    pub fn new(gop: &'a mut GraphicsOutput) -> Result<Self> {
        let size = gop.current_mode_info().resolution();

        Self::buffered(gop, size)
    }

    pub fn __sios_uga_open(output: &'a mut super::uga::UgaDraw) -> Result<Self> {
        let size = output.__sios_uga_mode()?;

        Self::buffered(output, size)
    }

    pub fn buffered(output: &'a mut dyn Blit, (width, height): (usize, usize)) -> Result<Self> {
        if !(1..=8192).contains(&width)
            || !(1..=8192).contains(&height)
            || width * height > 8192 * 4320
        {
            return Err(Status::BAD_BUFFER_SIZE.into());
        }

        let count = width * height;

        let mut pixels = Vec::new();

        pixels
            .try_reserve_exact(count)
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        pixels.resize(count, BltPixel::new(0, 0, 0));

        let mut dirty = Vec::new();

        dirty
            .try_reserve_exact(height)
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        dirty.resize(height, Row::default());

        Ok(Self {
            output,

            pixels,
            dirty,

            rows: height..0,

            width,
            height,
        })
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub const fn stride(&self) -> usize {
        self.width
    }

    #[inline]
    fn mark(&mut self, y: usize, left: usize, right: usize) {
        self.rows.start = self.rows.start.min(y);
        self.rows.end = self.rows.end.max(y + 1);

        self.dirty[y].add(Span(left as u16, right as u16));
    }

    pub fn present(&mut self) -> Result {
        let mut y = self.rows.start;

        while y < self.rows.end {
            let mut span = self.dirty[y].0;

            if span.1 == 0 {
                y += 1;
                continue;
            }

            const MAX_EXTRA_PIXELS: usize = 1024;

            let mut covered = usize::from(span.1 - span.0);

            let mut end = y + 1;

            while end < self.rows.end {
                let next = self.dirty[end].0;

                if next.1 == 0 || next.0 > span.1 || next.1 < span.0 {
                    break;
                }

                let merged = span.union(next);

                let area = usize::from(merged.1 - merged.0) * (end - y + 1);

                let used = covered + usize::from(next.1 - next.0);

                if area - used > MAX_EXTRA_PIXELS {
                    break;
                }

                covered = used;
                span = merged;

                end += 1;
            }

            let rect = Rect::new(
                span.0 as i32,
                y as i32,
                (span.1 - span.0) as u32,
                (end - y) as u32,
            );

            self.output.__sios_blt(&mut self.pixels, self.width, rect)?;

            let mut resume = end;

            for (offset, row) in self.dirty[y..end].iter_mut().enumerate() {
                row.0 = core::mem::take(&mut row.1);

                if row.0.1 != 0 {
                    resume = resume.min(y + offset);
                }
            }

            y = resume;
        }

        self.rows = self.height..0;

        Ok(())
    }

    #[inline]
    pub fn put_pixel(&mut self, x: usize, y: usize, color: Color) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }

        self.pixels[y * self.width + x] = BltPixel::new(color.r, color.g, color.b);

        self.mark(y, x, x + 1);

        true
    }

    #[inline]
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let pixel = self.pixels[y * self.width + x];

        Some(Color::rgb(pixel.red, pixel.green, pixel.blue))
    }

    pub fn clear(&mut self, color: Color) {
        __sios_fill(&mut self.pixels, BltPixel::new(color.r, color.g, color.b));

        self.dirty
            .fill(Row(Span(0, self.width as u16), Span::default()));

        self.rows = 0..self.height;
    }

    #[inline]
    pub(super) fn __sios_raster_rows(
        &mut self,
        visible: Rect,

        mut draw: impl FnMut(usize, usize, &mut [BltPixel]),
    ) {
        let x = visible.x as usize;
        let y = visible.y as usize;

        let right = x + visible.width as usize;

        for row in y..y + visible.height as usize {
            let start = row * self.width;

            draw(x, row, &mut self.pixels[start + x..start + right]);

            self.mark(row, x, right);
        }
    }

    pub(super) fn blend_rect(&mut self, visible: Rect, color: Color) {
        self.__sios_raster_rows(visible, |_, _, row| {
            for pixel in row {
                blend(pixel, color);
            }
        });
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Color) {
        if x >= self.width || y >= self.height || width == 0 || height == 0 {
            return;
        }

        let right = x + width.min(self.width - x);

        let bottom = y + height.min(self.height - y);

        let pixel = BltPixel::new(color.r, color.g, color.b);

        for row in y..bottom {
            let start = row * self.width;

            __sios_fill(&mut self.pixels[start + x..start + right], pixel);

            self.mark(row, x, right);
        }
    }
}

#[inline]
pub(super) fn blend(pixel: &mut BltPixel, color: Color) {
    let result = match color.a {
        0 => return,

        255 => color,

        _ => color.blend_over(Color::rgb(pixel.red, pixel.green, pixel.blue)),
    };

    *pixel = BltPixel::new(result.r, result.g, result.b);
}
