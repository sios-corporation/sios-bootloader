use super::{Color, FrameBuffer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        let right = self.x as i64 + self.width as i64;
        let bottom = self.y as i64 + self.height as i64;

        x >= self.x && y >= self.y && (x as i64) < right && (y as i64) < bottom
    }

    pub fn intersection(self, other: Self) -> Option<Self> {
        let left = (self.x as i64).max(other.x as i64);
        let top = (self.y as i64).max(other.y as i64);

        let right = (self.x as i64 + self.width as i64).min(other.x as i64 + other.width as i64);

        let bottom = (self.y as i64 + self.height as i64).min(other.y as i64 + other.height as i64);

        if right <= left || bottom <= top {
            return None;
        }

        Some(Self {
            x: left as i32,
            y: top as i32,
            width: (right - left) as u32,
            height: (bottom - top) as u32,
        })
    }
}

pub struct Renderer<'fb, 'gop> {
    framebuffer: &'fb mut FrameBuffer<'gop>,

    screen: Rect,
    limit: Rect,
    clip: Rect,
}

impl<'fb, 'gop> Renderer<'fb, 'gop> {
    pub fn new(framebuffer: &'fb mut FrameBuffer<'gop>) -> Self {
        let width = framebuffer.width().min(i32::MAX as usize) as u32;

        let height = framebuffer.height().min(i32::MAX as usize) as u32;

        let screen = Rect::new(0, 0, width, height);

        Self {
            framebuffer,
            screen,
            limit: screen,
            clip: screen,
        }
    }

    pub const fn width(&self) -> u32 {
        self.screen.width
    }

    pub const fn height(&self) -> u32 {
        self.screen.height
    }

    pub const fn dimensions(&self) -> (u32, u32) {
        (self.screen.width, self.screen.height)
    }

    pub fn set_clip(&mut self, rect: Rect) {
        self.clip = self
            .limit
            .intersection(rect)
            .unwrap_or(Rect::new(0, 0, 0, 0));
    }

    pub fn reset_clip(&mut self) {
        self.clip = self.limit;
    }

    pub fn clear(&mut self, color: Color) {
        if self.clip == self.screen {
            self.framebuffer.clear(color);
        } else {
            let rect = self.clip;

            self.framebuffer.fill_rect(
                rect.x as usize,
                rect.y as usize,
                rect.width as usize,
                rect.height as usize,
                color,
            );
        }
    }

    pub(super) fn intersects(&self, rect: Rect) -> bool {
        self.clip.intersection(rect).is_some()
    }

    pub fn region(&mut self, rect: Rect) -> Renderer<'_, 'gop> {
        let limit = self
            .clip
            .intersection(rect)
            .unwrap_or(Rect::new(0, 0, 0, 0));

        Renderer {
            framebuffer: &mut *self.framebuffer,

            screen: self.screen,

            limit,
            clip: limit,
        }
    }

    #[inline]
    fn blend_pixel_unchecked(&mut self, x: i32, y: i32, color: Color) -> bool {
        if color.a == 0 {
            return false;
        }

        let output = if color.a == 255 {
            color
        } else {
            let Some(background) = self.framebuffer.get_pixel(x as usize, y as usize) else {
                return false;
            };

            color.blend_over(background)
        };

        self.framebuffer.put_pixel(x as usize, y as usize, output)
    }

    pub fn draw_pixel(&mut self, x: i32, y: i32, color: Color) -> bool {
        if !self.clip.contains(x, y) || color.a == 0 {
            return false;
        }

        self.blend_pixel_unchecked(x, y, color)
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        if color.a == 0 {
            return;
        }

        let Some(visible) = rect.intersection(self.clip) else {
            return;
        };

        if color.a == 255 {
            self.framebuffer.fill_rect(
                visible.x as usize,
                visible.y as usize,
                visible.width as usize,
                visible.height as usize,
                color,
            );

            return;
        }

        self.framebuffer.blend_rect(visible, color);
    }

    #[inline]
    pub(super) fn raster_rows(
        &mut self,
        rect: Rect,

        draw: impl FnMut(usize, usize, &mut [uefi::proto::console::gop::BltPixel]),
    ) {
        if let Some(visible) = self.clip.intersection(rect) {
            self.framebuffer.__sios_raster_rows(visible, draw);
        }
    }

    pub fn shade(&mut self, rect: Rect, mut effect: impl FnMut(Point, Color) -> Color) {
        self.raster_rows(rect, |x, y, row| {
            for (dx, pixel) in row.iter_mut().enumerate() {
                let color = effect(
                    Point::new((x + dx) as i32, y as i32),
                    Color::rgb(pixel.red, pixel.green, pixel.blue),
                );

                super::framebuffer::blend(pixel, color);
            }
        });
    }

    pub fn draw_rect(&mut self, rect: Rect, color: Color) {
        if rect.is_empty() || !self.intersects(rect) {
            return;
        }

        let w = rect.width;
        let h = rect.height;

        self.fill_rect(Rect::new(rect.x, rect.y, w, 1), color);

        if h > 1 {
            let bottom = (i64::from(rect.y) + i64::from(h) - 1).min(i32::MAX as i64) as i32;

            self.fill_rect(Rect::new(rect.x, bottom, w, 1), color);
        }

        if h > 2 {
            let y = rect.y.saturating_add(1);

            self.fill_rect(Rect::new(rect.x, y, 1, h - 2), color);

            if w > 1 {
                let right = (i64::from(rect.x) + i64::from(w) - 1).min(i32::MAX as i64) as i32;

                self.fill_rect(Rect::new(right, y, 1, h - 2), color);
            }
        }
    }

    pub fn draw_line(&mut self, start: Point, end: Point, color: Color) {
        if self.clip.is_empty() || color.a == 0 {
            return;
        }

        let steep = start.y.abs_diff(end.y) > start.x.abs_diff(end.x);

        let axes = |p: Point| {
            if steep {
                (i64::from(p.y), i64::from(p.x))
            } else {
                (i64::from(p.x), i64::from(p.y))
            }
        };

        let (a, b) = axes(start);
        let (c, d) = axes(end);

        let (lo, edge) = axes(Point::new(self.clip.x, self.clip.y));

        let (len, cross) = if steep {
            (self.clip.height, self.clip.width)
        } else {
            (self.clip.width, self.clip.height)
        };

        let hi = lo + i64::from(len) - 1;

        if b.max(d) < edge || b.min(d) >= edge + i64::from(cross) {
            return;
        }

        let left = a.min(c).max(lo);
        let right = a.max(c).min(hi);

        if left > right {
            return;
        }

        if b == d {
            let n = (right - left + 1) as u32;

            let rect = if steep {
                Rect::new(b as i32, left as i32, 1, n)
            } else {
                Rect::new(left as i32, b as i32, n, 1)
            };

            self.fill_rect(rect, color);

            return;
        }

        let major = a.abs_diff(c);
        let minor = b.abs_diff(d);

        let step = (c - a).signum();
        let drift = (d - b).signum();

        let mut x = a.clamp(left, right);

        let phase = x.abs_diff(a) * minor + major / 2;

        let mut y = b + drift * (phase / major) as i64;

        let mut error = phase % major;

        for _ in left..=right {
            let (px, py) = if steep { (y, x) } else { (x, y) };

            self.draw_pixel(px as i32, py as i32, color);

            x += step;
            error += minor;

            if error >= major {
                error -= major;
                y += drift;
            }
        }
    }

    pub fn draw_circle(&mut self, center: Point, radius: u32, color: Color) {
        let max_radius = self.screen.width.max(self.screen.height);

        if radius > max_radius {
            return;
        }

        let mut x = radius as i64;
        let mut y = 0i64;

        let mut decision = 1 - x;

        while x >= y {
            self.plot_circle_points(center.x as i64, center.y as i64, x, y, color);

            y += 1;

            if decision < 0 {
                decision += 2 * y + 1;
            } else {
                x -= 1;
                decision += 2 * (y - x) + 1;
            }
        }
    }

    pub fn fill_circle(&mut self, center: Point, radius: u32, color: Color) {
        let max_radius = self.screen.width.max(self.screen.height);

        if radius > max_radius {
            return;
        }

        let radius = radius as i64;
        let radius_squared = (radius * radius) as u64;

        let top = i64::from(self.clip.y) - i64::from(center.y);

        let end = top + i64::from(self.clip.height);

        for dy in top.max(-radius)..end.min(radius + 1) {
            let remaining = radius_squared - (dy * dy) as u64;
            let dx = remaining.isqrt() as i64;

            let y = center.y as i64 + dy;

            if y < i32::MIN as i64 || y > i32::MAX as i64 {
                continue;
            }

            let left = (center.x as i64 - dx).max(self.clip.x as i64);

            let clip_right = self.clip.x as i64 + self.clip.width as i64 - 1;

            let right = (center.x as i64 + dx).min(clip_right);

            if right < left {
                continue;
            }

            self.fill_rect(
                Rect::new(left as i32, y as i32, (right - left + 1) as u32, 1),
                color,
            );
        }
    }

    fn plot_circle_points(&mut self, center_x: i64, center_y: i64, x: i64, y: i64, color: Color) {
        let points = [
            (center_x + x, center_y + y),
            (center_x + y, center_y + x),
            (center_x - y, center_y + x),
            (center_x - x, center_y + y),
            (center_x - x, center_y - y),
            (center_x - y, center_y - x),
            (center_x + y, center_y - x),
            (center_x + x, center_y - y),
        ];

        for (index, (px, py)) in points.into_iter().enumerate() {
            if (x == y || y == 0) && points[..index].contains(&(px, py)) {
                continue;
            }

            if let (Ok(x), Ok(y)) = (i32::try_from(px), i32::try_from(py)) {
                self.draw_pixel(x, y, color);
            }
        }
    }

    pub fn opaque_layer(&mut self, rect: Rect, radius: u32, color: Color, base: Color) {
        use super::framebuffer::__sios_fill;

        use uefi::proto::console::gop::BltPixel;

        let fg = BltPixel::new(color.r, color.g, color.b);

        let bg = BltPixel::new(base.r, base.g, base.b);

        self.raster_rows(self.clip, |x, y, row| {
            let Some((left, right)) = rounded_rect_span(rect, radius, y as i64) else {
                __sios_fill(row, bg);
                return;
            };

            let left = (left - x as i64).clamp(0, row.len() as i64) as usize;

            let right = (right - x as i64).clamp(0, row.len() as i64) as usize;

            __sios_fill(&mut row[..left], bg);

            __sios_fill(&mut row[left..right], fg);

            __sios_fill(&mut row[right..], bg);
        });
    }

    pub fn fill_rounded_rect(&mut self, rect: Rect, radius: u32, color: Color) {
        let Some(visible) = rect.intersection(self.clip) else {
            return;
        };

        let radius = radius.min(rect.width / 2).min(rect.height / 2);

        let mid_top = i64::from(rect.y) + i64::from(radius);

        let mid_end = i64::from(rect.y) + i64::from(rect.height) - i64::from(radius);

        let start = i64::from(visible.y);

        let end = start + i64::from(visible.height);

        let top = mid_top.clamp(start, end);

        let bottom = mid_end.clamp(start, end);

        if bottom > top {
            self.fill_rect(
                Rect::new(visible.x, top as i32, visible.width, (bottom - top) as u32),
                color,
            );
        }

        for y in (start..top).chain(bottom..end) {
            if let Some((left, right)) = rounded_rect_span(rect, radius, y) {
                self.fill_horizontal_span(y as i32, left, right, color);
            }
        }
    }

    fn fill_horizontal_span(&mut self, y: i32, left: i64, right: i64, color: Color) {
        let clip_left = self.clip.x as i64;

        let clip_right = clip_left + self.clip.width as i64;

        let left = left.max(clip_left);
        let right = right.min(clip_right);

        if right <= left {
            return;
        }

        self.fill_rect(Rect::new(left as i32, y, (right - left) as u32, 1), color);
    }

    pub fn draw_rounded_rect(&mut self, rect: Rect, radius: u32, color: Color) {
        let Some(visible) = rect.intersection(self.clip) else {
            return;
        };

        let inner = Rect::new(
            rect.x.saturating_add(1),
            rect.y.saturating_add(1),
            rect.width.saturating_sub(2),
            rect.height.saturating_sub(2),
        );

        let inner_radius = radius.saturating_sub(1);

        let bottom = visible.y as i64 + visible.height as i64;

        for y in visible.y as i64..bottom {
            let Some((outer_left, outer_right)) = rounded_rect_span(rect, radius, y) else {
                continue;
            };

            if let Some((inner_left, inner_right)) = rounded_rect_span(inner, inner_radius, y) {
                let inner_left = inner_left.clamp(outer_left, outer_right);

                let inner_right = inner_right.clamp(outer_left, outer_right);

                self.fill_horizontal_span(y as i32, outer_left, inner_left, color);

                self.fill_horizontal_span(y as i32, inner_right, outer_right, color);
            } else {
                self.fill_horizontal_span(y as i32, outer_left, outer_right, color);
            }
        }
    }
}

fn rounded_rect_span(rect: Rect, radius: u32, y: i64) -> Option<(i64, i64)> {
    if rect.is_empty() {
        return None;
    }

    let top = rect.y as i64;
    let bottom = top + rect.height as i64;

    if y < top || y >= bottom {
        return None;
    }

    let radius = radius.min(rect.width / 2).min(rect.height / 2) as i64;

    let left = rect.x as i64;
    let width = rect.width as i64;
    let height = rect.height as i64;

    if radius == 0 {
        return Some((left, left + width));
    }

    let local_y = y - top;

    let dy = if local_y < radius {
        radius - local_y
    } else if local_y >= height - radius {
        local_y - (height - radius - 1)
    } else {
        0
    };

    if dy == 0 {
        return Some((left, left + width));
    }

    let remaining = radius * radius - dy * dy;

    let dx = (remaining as u64).isqrt() as i64;

    Some((left + radius - dx, left + width - radius + dx))
}
