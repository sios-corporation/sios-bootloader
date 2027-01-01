use uefi::{
    Result,
    proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput},
};

use super::{Rect, framebuffer::Blit};

impl Blit for GraphicsOutput {
    fn __sios_blt(&mut self, pixels: &mut [BltPixel], pitch: usize, area: Rect) -> Result {
        let pos = (area.x as usize, area.y as usize);

        let dims = (area.width as usize, area.height as usize);

        self.blt(BltOp::BufferToVideo {
            buffer: pixels,

            src: BltRegion::SubRectangle {
                coords: pos,
                px_stride: pitch,
            },

            dest: pos,
            dims,
        })
    }
}
