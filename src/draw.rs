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

#[allow(clippy::too_many_arguments)]
pub fn draw_filled_triangle(
    framebuffer: &mut Framebuffer,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
    c: Rgba,
) {
    debug_assert!(
        x0 < framebuffer.width()
            && x1 < framebuffer.width()
            && x2 < framebuffer.width()
            && y0 < framebuffer.height()
            && y1 < framebuffer.height()
            && y2 < framebuffer.height()
    );

    let mut vertices = [(x0, y0), (x1, y1), (x2, y2)];
    vertices.sort_unstable_by_key(|&(_, y)| y);

    let [(x0, y0), (x1, y1), (x2, y2)] = vertices;

    if y0 == y2 {
        return;
    }

    let mx = ((x2 as f32 - x0 as f32) * (y1 - y0) as f32 / (y2 - y0) as f32 + x0 as f32) as usize;
    let my = y1;

    draw_flat_bottom_triangle(framebuffer, x0, y0, x1, my, mx, c);
    draw_flat_top_triangle(framebuffer, x1, my, mx, x2, y2, c);
}

fn draw_flat_bottom_triangle(
    framebuffer: &mut Framebuffer,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    x2: usize,
    c: Rgba,
) {
    if y0 == y1 {
        return;
    }

    let left = x1.min(x2);
    let right = x1.max(x2);

    let dy = (y1 - y0) as f32;

    let inv_slope_1 = (left as f32 - x0 as f32) / dy;
    let inv_slope_2 = (right as f32 - x0 as f32) / dy;

    let mut x_start = x0 as f32;
    let mut x_end = x0 as f32;

    let width = framebuffer.width();
    let pixel = c.to_bgrx32();

    for y in y0..=y1 {
        let start = (x_start + 0.5) as u32 as usize;
        let end = (x_end + 0.5) as u32 as usize;

        let offset = y * width;

        framebuffer.data[offset + start..=offset + end].fill(pixel);

        x_start += inv_slope_1;
        x_end += inv_slope_2;
    }
}

fn draw_flat_top_triangle(
    framebuffer: &mut Framebuffer,
    x0: usize,
    y0: usize,
    x1: usize,
    x2: usize,
    y2: usize,
    c: Rgba,
) {
    if y0 == y2 {
        return;
    }

    let left = x0.min(x1);
    let right = x0.max(x1);

    let dy = (y2 - y0) as f32;

    let inv_slope_1 = (x2 as f32 - left as f32) / dy;
    let inv_slope_2 = (x2 as f32 - right as f32) / dy;

    let mut x_start = x2 as f32;
    let mut x_end = x2 as f32;

    let width = framebuffer.width();
    let pixel = c.to_bgrx32();

    for y in (y0..=y2).rev() {
        let start = (x_start + 0.5) as u32 as usize;
        let end = (x_end + 0.5) as u32 as usize;

        let offset = y * width;

        framebuffer.data[offset + start..=offset + end].fill(pixel);

        x_start -= inv_slope_1;
        x_end -= inv_slope_2;
    }
}
