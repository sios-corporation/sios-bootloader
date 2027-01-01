use uefi::{
    Result, Status, StatusExt,
    proto::{console::gop::BltPixel, unsafe_protocol},
};

use super::framebuffer::Blit;

#[repr(C)]
#[unsafe_protocol("982c298b-f4fa-41cb-b838-77aa688fb839")]
pub struct UgaDraw {
    get_mode:
        unsafe extern "efiapi" fn(*mut Self, *mut u32, *mut u32, *mut u32, *mut u32) -> Status,

    set_mode: unsafe extern "efiapi" fn(*mut Self, u32, u32, u32, u32) -> Status,

    blt: unsafe extern "efiapi" fn(
        *mut Self,

        *mut BltPixel,

        u32,

        usize,
        usize,

        usize,
        usize,

        usize,
        usize,

        usize,
    ) -> Status,
}

impl UgaDraw {
    pub(crate) fn __sios_uga_mode(&mut self) -> Result<(usize, usize)> {
        let mut width = 0;
        let mut height = 0;

        let mut depth = 0;
        let mut refresh_rate = 0;

        unsafe { (self.get_mode)(self, &mut width, &mut height, &mut depth, &mut refresh_rate) }
            .to_result()?;

        Ok((width as usize, height as usize))
    }
}

impl Blit for UgaDraw {
    fn __sios_blt(&mut self, pixels: &mut [BltPixel], pitch: usize, area: super::Rect) -> Result {
        const BUFFER_TO_VIDEO: u32 = 2;

        let (x, y) = (area.x as usize, area.y as usize);

        let (width, height) = (area.width as usize, area.height as usize);

        if pitch == 0
            || area.is_empty()
            || x.saturating_add(width) > pitch
            || y.saturating_add(height) > pixels.len() / pitch
        {
            return Err(Status::BAD_BUFFER_SIZE.into());
        }

        unsafe {
            (self.blt)(
                self,
                pixels.as_mut_ptr(),
                BUFFER_TO_VIDEO,
                x,
                y,
                x,
                y,
                width,
                height,
                pitch * 4,
            )
        }
        .to_result()
    }
}
