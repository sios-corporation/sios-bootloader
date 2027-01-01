#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use sios_render::{Color, FrameBuffer, Rect, Renderer, Status};

pub trait Layer: Copy + PartialEq {
    fn bounds(&self) -> Rect;

    fn surface(&self) -> (Color, u32) {
        (Color::TRANSPARENT, 0)
    }

    fn empty(&self) -> bool {
        false
    }

    fn plain(&self) -> bool {
        false
    }

    fn paint(&self, renderer: &mut Renderer<'_, '_>);

    fn change(&self, _old: &Self) -> Option<Rect> {
        Some(self.bounds())
    }
}

fn covers(layer: &impl Layer, area: Rect) -> bool {
    if layer.empty() {
        return false;
    }

    let (color, radius) = layer.surface();

    let bounds = layer.bounds();

    if color.a != 255 || bounds.intersection(area) != Some(area) {
        return false;
    }

    let radius = radius.min(bounds.width / 2).min(bounds.height / 2);

    let dx = (i64::from(area.x) - i64::from(bounds.x)) as u32;

    let dy = (i64::from(area.y) - i64::from(bounds.y)) as u32;

    (dx >= radius && bounds.width - dx - area.width >= radius)
        || (dy >= radius && bounds.height - dy - area.height >= radius)
}

pub struct Moonrise<'a, 'g, L> {
    fb: &'a mut FrameBuffer<'g>,

    bg: Color,

    old: Vec<L>,

    dirty: Vec<Rect>,

    limit: usize,

    first: bool,
}

impl<'a, 'g, L: Layer> Moonrise<'a, 'g, L> {
    pub fn new(fb: &'a mut FrameBuffer<'g>, bg: Color, limit: usize) -> Result<Self, Status> {
        if bg.a != 255 {
            return Err(Status::INVALID_PARAMETER);
        }

        let mut old = Vec::new();

        let mut dirty = Vec::new();

        old.try_reserve_exact(limit)
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        dirty
            .try_reserve_exact(limit.saturating_mul(2).max(1))
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        Ok(Self {
            fb,
            bg,
            old,
            dirty,
            limit,
            first: true,
        })
    }

    pub fn present(&mut self, stack: &[L]) -> Result<(), Status> {
        if stack.len() > self.limit {
            return Err(Status::OUT_OF_RESOURCES);
        }

        let screen = Rect::new(0, 0, self.fb.width() as u32, self.fb.height() as u32);

        self.dirty.clear();

        if self.first {
            self.dirty.push(screen);

            self.old.extend_from_slice(stack);
        } else {
            let count = self.old.len().max(stack.len());

            for i in 0..count {
                let previous = self.old.get(i);

                let current = stack.get(i);

                if previous == current {
                    continue;
                }

                let areas = match (previous, current) {
                    (Some(old), Some(new)) if old.bounds() == new.bounds() => {
                        [new.change(old), None]
                    }

                    _ => [previous.map(Layer::bounds), current.map(Layer::bounds)],
                };

                if let Some(&layer) = current {
                    if i < self.old.len() {
                        self.old[i] = layer;
                    } else {
                        self.old.push(layer);
                    }
                }

                for rect in areas.into_iter().flatten() {
                    let Some(area) = screen.intersection(rect) else {
                        continue;
                    };

                    if stack.iter().skip(i + 1).any(|layer| covers(layer, area)) {
                        continue;
                    }

                    if self
                        .dirty
                        .iter()
                        .any(|r| r.intersection(area) == Some(area))
                    {
                        continue;
                    }

                    self.dirty.retain(|r| area.intersection(*r) != Some(*r));

                    self.dirty.push(area);
                }
            }
        }

        let mut renderer = Renderer::new(self.fb);

        for &area in &self.dirty {
            let mut output = renderer.region(area);

            let mut start = 0;

            let mut base = Some(self.bg);

            if let Some(i) = stack.iter().rposition(|layer| covers(layer, area)) {
                start = i;

                if stack[i].plain() {
                    base = Some(stack[i].surface().0);

                    start += 1;
                }
            }

            for layer in &stack[start..] {
                let bounds = layer.bounds();

                if layer.empty() || bounds.intersection(area).is_none() {
                    continue;
                }

                let (color, radius) = layer.surface();

                match base.take() {
                    Some(bg) if color.a == 255 => {
                        output.opaque_layer(bounds, radius, color, bg);
                    }

                    background => {
                        if let Some(bg) = background {
                            output.clear(bg);
                        }

                        if color.a != 0 {
                            output.fill_rounded_rect(bounds, radius, color);
                        }
                    }
                }

                layer.paint(&mut output.region(bounds));
            }

            if let Some(bg) = base {
                output.clear(bg);
            }
        }

        self.old.truncate(stack.len());

        self.first = false;

        self.flush()
    }

    pub fn flush(&mut self) -> Result<(), Status> {
        self.fb.present().map_err(|error| error.status())
    }
}
