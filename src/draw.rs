use crate::Framebuffer;
use crate::color::Rgba;

pub fn draw_rect(framebuffer: &mut Framebuffer, x: usize, y: usize, w: usize, h: usize, c: Rgba) {
    debug_assert!(x + w <= framebuffer.width() && y + h <= framebuffer.height());

    let width = framebuffer.width();
    let pixel = c.to_bgrx32();

    for yi in y..y + h {
        let start = yi * width + x;
        framebuffer.data[start..start + w].fill(pixel);
    }
}

pub fn draw_line(
    framebuffer: &mut Framebuffer,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    c: Rgba,
) {
    debug_assert!(
        x0 < framebuffer.width()
            && x1 < framebuffer.width()
            && y0 < framebuffer.height()
            && y1 < framebuffer.height()
    );

    let dx = x1 as isize - x0 as isize;
    let dy = y1 as isize - y0 as isize;

    let steps = dx.unsigned_abs().max(dy.unsigned_abs());

    if steps == 0 {
        draw_rect(framebuffer, x0, y0, 1, 1, c);
        return;
    }

    let x_inc = dx as f32 / steps as f32;
    let y_inc = dy as f32 / steps as f32;

    let mut x = x0 as f32;
    let mut y = y0 as f32;

    let width = framebuffer.width();
    let pixel = c.to_bgrx32();

    for _ in 0..=steps {
        let offset = (y + 0.5) as u32 as usize * width + (x + 0.5) as u32 as usize;

        framebuffer.data[offset] = pixel;

        x += x_inc;
        y += y_inc;
    }
}
