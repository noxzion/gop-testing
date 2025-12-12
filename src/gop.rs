use uefi_raw::protocol::console::GraphicsOutputProtocol;
use crate::framebuffer::Framebuffer;

pub struct GopInfo {
    pub framebuffer_base: *mut u8,
    pub framebuffer_size: usize,
    pub width: usize,
    pub height: usize,
    pub stride: usize,
}

pub unsafe fn init_gop(st_raw: &uefi_raw::table::system::SystemTable) -> Option<GopInfo> {
    if let Some(boot_services) = st_raw.boot_services.as_ref() {
        let mut handles_buffer: alloc::vec::Vec<uefi_raw::Handle> = alloc::vec::Vec::new();
        handles_buffer.resize(128, core::ptr::null_mut());
        let mut num_handles = handles_buffer.len();

        let gop_guid = GraphicsOutputProtocol::GUID;

        let status = ((*boot_services).locate_handle)(
            2,
            &gop_guid as *const _,
            core::ptr::null_mut(),
            &mut num_handles,
            handles_buffer.as_mut_ptr(),
        );

        if status.is_success() && num_handles > 0 {
            let mut gop_interface: *mut core::ffi::c_void = core::ptr::null_mut();
            let open_status = ((*boot_services).open_protocol)(
                handles_buffer[0],
                &gop_guid as *const _,
                &mut gop_interface,
                st_raw.firmware_vendor as uefi_raw::Handle,
                core::ptr::null_mut(),
                0x00000002,
            );

            if open_status.is_success() && !gop_interface.is_null() {
                let gop = gop_interface as *mut GraphicsOutputProtocol;
                let mode = (*gop).mode.as_ref().unwrap();
                let mode_info = (*mode).info.as_ref().unwrap();

                let width = (*mode_info).horizontal_resolution as usize;
                let height = (*mode_info).vertical_resolution as usize;
                let stride = (*mode_info).pixels_per_scan_line as usize;
                let fb_base = (*mode).frame_buffer_base as *mut u8;
                let fb_size = (*mode).frame_buffer_size as usize;

                return Some(GopInfo {
                    framebuffer_base: fb_base,
                    framebuffer_size: fb_size,
                    width,
                    height,
                    stride,
                });
            }
        }
    }
    None
}

pub unsafe fn create_framebuffer<'a>(gop_info: &GopInfo) -> Framebuffer<'a> {
    let framebuffer_slice = core::slice::from_raw_parts_mut(
        gop_info.framebuffer_base,
        gop_info.framebuffer_size,
    );

    Framebuffer::new(
        framebuffer_slice,
        gop_info.width,
        gop_info.height,
        gop_info.stride,
    )
}
