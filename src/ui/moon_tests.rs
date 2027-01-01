use super::*;

use crate::graphics::{Blit, BltPixel, Color, FrameBuffer, Rect, Renderer};

use sios_moonrise::{Layer, Moonrise};

use alloc::vec::Vec;

#[derive(Default)]
struct Output(Vec<Rect>);

impl Blit for Output {
    fn __sios_blt(&mut self, _: &mut [BltPixel], _: usize, area: Rect) -> uefi::Result {
        self.0.push(area);

        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BoxLayer(Rect, Color);

impl Layer for BoxLayer {
    fn bounds(&self) -> Rect {
        self.0
    }

    fn surface(&self) -> (Color, u32) {
        (self.1, 0)
    }

    fn paint(&self, _: &mut Renderer<'_, '_>) {}
}

#[test]
fn cover_move_and_blend() {
    let mut output = Output::default();

    let mut fb = FrameBuffer::buffered(&mut output, (160, 100)).unwrap();

    let rect = Rect::new(0, 0, 30, 30);

    let red = BoxLayer(rect, Color::rgb(255, 0, 0));

    let blue = BoxLayer(rect, Color::rgb(0, 0, 255));

    let moved = BoxLayer(Rect::new(70, 0, 30, 30), blue.1);

    let alpha = BoxLayer(rect, blue.1.with_alpha(128));

    let mut compositor = Moonrise::new(&mut fb, Color::BLACK, 3).unwrap();

    compositor.present(&[red, blue]).unwrap();

    compositor
        .present(&[BoxLayer(rect, Color::WHITE), blue])
        .unwrap();

    compositor.present(&[red, moved]).unwrap();

    compositor.present(&[red, moved, alpha]).unwrap();

    drop(compositor);

    assert_eq!(fb.get_pixel(1, 1), Some(Color::rgb(127, 0, 128)),);

    assert_eq!(fb.get_pixel(71, 1), Some(blue.1),);

    drop(fb);

    assert_eq!(output.0, [Rect::new(0, 0, 160, 100), rect, moved.0, rect,],);
}

#[test]
fn timer_and_idle() {
    let mut output = Output::default();

    let mut fb = FrameBuffer::buffered(&mut output, (640, 400)).unwrap();

    let mut ui = Ui::<8>::new(&mut fb, Color::BLACK).unwrap();

    let panel = ui.panel(ui.root()).unwrap();

    let timer = ui.label(panel, "Boot in 15s").unwrap();

    ui.present().unwrap();

    ui.set_text(timer, "Boot in 14s").unwrap();

    ui.present().unwrap();

    ui.present().unwrap();

    drop(ui);
    drop(fb);

    assert_eq!(output.0.len(), 2);

    assert_eq!((output.0[1].width, output.0[1].height,), (6, 7),);
}
