use crate::font;

pub struct Framebuffer<'a> {
    pub buffer: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub stride: usize,
}

impl<'a> Framebuffer<'a> {
    pub fn new(buffer: &'a mut [u8], width: usize, height: usize, stride: usize) -> Self {
        Self {
            buffer,
            width,
            height,
            stride,
        }
    }

    pub fn clear(&mut self, r: u8, g: u8, b: u8) {
        for i in (0..self.buffer.len()).step_by(4) {
            if i + 3 < self.buffer.len() {
                self.buffer[i] = b;
                self.buffer[i + 1] = g;
                self.buffer[i + 2] = r;
                self.buffer[i + 3] = 0;
            }
        }
    }

    pub fn draw_char(&mut self, ch: char, x: usize, y: usize, r: u8, g: u8, b: u8, scale: usize) {
        if let Some(bitmap) = font::get_char_bitmap(ch) {
            for (row, &byte) in bitmap.iter().enumerate() {
                for col in 0..8 {
                    if (byte & (1 << (7 - col))) != 0 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let px = x + col * scale + sx;
                                let py = y + row * scale + sy;
                                if px < self.width && py < self.height {
                                    let offset = (py * self.stride + px) * 4;
                                    if offset + 3 < self.buffer.len() {
                                        self.buffer[offset] = b;
                                        self.buffer[offset + 1] = g;
                                        self.buffer[offset + 2] = r;
                                        self.buffer[offset + 3] = 0;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_text(&mut self, text: &str, x: usize, y: usize, r: u8, g: u8, b: u8, scale: usize) {
        let mut current_x = x;
        for ch in text.chars() {
            if ch == ' ' {
                current_x += 4 * scale;
            } else {
                self.draw_char(ch, current_x, y, r, g, b, scale);
                current_x += 8 * scale + 1;
            }
        }
    }
}
