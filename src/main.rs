#![no_main]
#![no_std]

extern crate alloc;

mod font;
mod framebuffer;
mod gop;

use uefi::allocator::Allocator;

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let st_raw = unsafe { uefi::table::system_table_raw().unwrap().as_ref() };

    unsafe {
        if let Some(gop_info) = gop::init_gop(st_raw) {
            let mut fb = gop::create_framebuffer(&gop_info);

            fb.clear(0, 0, 255);

            fb.draw_text("Latin: ABCDEFGHIJKLMNOPQRSTUVWXYZ", 20, 36, 255, 255, 255, 2);
            fb.draw_text("          abcdefghijklmnopqrstuvwxyz", 20, 61, 255, 255, 255, 2);
            
            fb.draw_text("Кириллица: АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ", 20, 96, 0, 255, 255, 2);
            fb.draw_text("           абвгдеёжзийклмнопрстуфхцчшщъыьэюя", 20, 121, 0, 255, 255, 2);
            
            fb.draw_text("Цифры: 0123456789", 20, 156, 255, 255, 0, 2);
            fb.draw_text("Знаки: !.,-:;?", 20, 181, 255, 255, 0, 2);

            if let Some(stdin) = st_raw.stdin.as_ref() {
                let _ = ((*stdin).reset)(st_raw.stdin, false.into());
                loop {
                    let mut key = core::mem::MaybeUninit::uninit();
                    let status = ((*stdin).read_key_stroke)(st_raw.stdin, key.as_mut_ptr());
                    if status.is_success() {
                        break;
                    }
                }
            }

            return Status::SUCCESS;
        }

        if let Some(stdout) = st_raw.stdout.as_ref() {
            let _ = ((*stdout).clear_screen)(st_raw.stdout);
            
            let text = "GOP not available\0";
            let mut utf16: alloc::vec::Vec<u16> = text.encode_utf16().collect();
            utf16.push(0);
            let _ = ((*stdout).output_string)(st_raw.stdout, utf16.as_ptr());
        }
    }

    Status::SUCCESS
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}