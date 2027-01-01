use super::{paint::Tile, *};

use alloc::vec::Vec;

use crate::graphics::{Color, FrameBuffer, Rect, Status};

use sios_moonrise::Moonrise;

pub type UiResult<T> = Result<T, Status>;

fn invalid<T>(_: T) -> Status {
    Status::INVALID_PARAMETER
}

pub struct Ui<'a, 'g, const N: usize = 32> {
    moon: Moonrise<'a, 'g, Tile>,

    tree: UiTree<N>,

    root: ElementId,

    viewport: Rect,

    rebuild: bool,

    stack: Vec<Tile>,

    slots: [Option<usize>; N],

    pending: bool,
}

impl<'a, 'g, const N: usize> Ui<'a, 'g, N> {
    pub fn new(framebuffer: &'a mut FrameBuffer<'g>, background: Color) -> UiResult<Self> {
        let viewport = Rect::new(
            0,
            0,
            framebuffer.width() as u32,
            framebuffer.height() as u32,
        );

        let mut tree = UiTree::new();

        let root = tree.create_root().map_err(invalid)?;

        let mut stack = Vec::new();

        stack
            .try_reserve_exact(N)
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        Ok(Self {
            moon: Moonrise::new(framebuffer, background, N)?,

            tree,
            root,
            viewport,

            rebuild: true,

            stack,

            slots: [None; N],

            pending: true,
        })
    }

    pub fn root(&self) -> ElementId {
        self.root
    }

    pub fn set_viewport(&mut self, viewport: Rect) {
        if self.viewport != viewport {
            self.viewport = viewport;

            self.rebuild = true;
        }
    }

    pub fn add(&mut self, parent: ElementId, element: Element) -> UiResult<ElementId> {
        let id = self.tree.create_element(parent, element).map_err(invalid)?;

        self.rebuild = true;

        Ok(id)
    }

    pub fn remove(&mut self, id: ElementId) -> UiResult<()> {
        self.tree.remove(id).map_err(invalid)?;

        self.rebuild = true;

        Ok(())
    }

    pub fn panel(&mut self, parent: ElementId) -> UiResult<ElementId> {
        self.add(parent, Panel::new())
    }

    pub fn list(&mut self, parent: ElementId) -> UiResult<ElementId> {
        self.add(parent, List::new())
    }

    pub fn label(&mut self, parent: ElementId, text: &str) -> UiResult<ElementId> {
        self.add(parent, Label::new(text).map_err(invalid)?)
    }

    pub fn button(&mut self, parent: ElementId, text: &str) -> UiResult<ElementId> {
        self.add(parent, Button::new(text).map_err(invalid)?)
    }

    fn sync(&mut self, id: ElementId, element: Element) {
        if self.rebuild {
            return;
        }

        if let Some(index) = self.slots[id.index() as usize] {
            self.stack[index].1 = element;

            self.pending = true;
        }
    }

    pub fn style(&mut self, id: ElementId, update: impl FnOnce(Style) -> Style) -> UiResult<()> {
        let element = self.tree.element_mut(id).map_err(invalid)?;

        let old = *element.style();

        let new = update(old);

        if old == new {
            return Ok(());
        }

        let geometry = |style: Style| {
            (
                style.width(),
                style.height(),
                style.padding(),
                style.gap(),
                style.direction(),
            )
        };

        if geometry(old) != geometry(new) {
            self.rebuild = true;
        }

        element.set_style(new);

        let snapshot = *element;

        self.sync(id, snapshot);

        Ok(())
    }

    pub fn set_text(&mut self, id: ElementId, text: &str) -> UiResult<()> {
        let element = self.tree.element_mut(id).map_err(invalid)?;

        if element.text() != text {
            element.set_text(text).map_err(invalid)?;

            let snapshot = *element;

            self.sync(id, snapshot);
        }

        Ok(())
    }

    pub fn set_visible(&mut self, id: ElementId, visible: bool) -> UiResult<()> {
        let element = self.tree.element_mut(id).map_err(invalid)?;

        if element.is_visible() != visible {
            element.set_visible(visible);

            self.rebuild = true;
        }

        Ok(())
    }

    pub fn set_enabled(&mut self, id: ElementId, enabled: bool) -> UiResult<()> {
        self.tree
            .element_mut(id)
            .map_err(invalid)?
            .set_enabled(enabled);

        Ok(())
    }

    pub fn present(&mut self) -> UiResult<()> {
        if self.rebuild {
            let layout = LayoutEngine::compute(&self.tree, self.viewport).map_err(invalid)?;

            self.pending = true;

            self.slots.fill(None);
            self.stack.clear();

            for id in self.tree.depth_first().ok_or(Status::ABORTED)? {
                let element = self.tree.element(id).map_err(invalid)?;

                let rect = layout.rect(id).unwrap_or(Rect::new(0, 0, 0, 0));

                if !rect.is_empty() {
                    self.slots[id.index() as usize] = Some(self.stack.len());
                }

                self.stack.push(Tile(rect, *element));
            }

            self.rebuild = false;
        }

        if !self.pending {
            return Ok(());
        }

        self.moon.present(&self.stack)?;

        self.pending = false;

        Ok(())
    }
}
