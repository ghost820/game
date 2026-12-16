use crate::Framebuffer;
use crate::color::Rgba;

pub fn draw_rect(framebuffer: &mut Framebuffer, x: usize, y: usize, w: usize, h: usize, c: Rgba) {
    debug_assert!(x + w <= framebuffer.width() && y + h <= framebuffer.height());

    let bpp = framebuffer.bpp();
    let buffer_width = framebuffer.width() * bpp;
    let buffer = &mut framebuffer.data;
    let x = x * bpp;
    let w = w * bpp;

    let b = c.b255();
    let g = c.g255();
    let r = c.r255();

    for yi in y..y + h {
        let start = yi * buffer_width + x;
        let row = &mut buffer[start..start + w];

        match bpp {
            3 => row.as_chunks_mut::<3>().0.fill([b, g, r]),
            4 => row.as_chunks_mut::<4>().0.fill([b, g, r, 0]),
            _ => unreachable!("unsupported pixel format"),
        }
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

    let bpp = framebuffer.bpp();
    let buffer_width = framebuffer.width() * bpp;
    let buffer = &mut framebuffer.data;

    let b = c.b255();
    let g = c.g255();
    let r = c.r255();

    for _ in 0..=steps {
        let offset = (y + 0.5) as u32 as usize * buffer_width + (x + 0.5) as u32 as usize * bpp;

        match bpp {
            3 => {
                let pixel = &mut buffer[offset..offset + 3];

                pixel[0] = b;
                pixel[1] = g;
                pixel[2] = r;
            }
            4 => {
                let pixel = &mut buffer[offset..offset + 4];

                pixel[0] = b;
                pixel[1] = g;
                pixel[2] = r;
                pixel[3] = 0;
            }
            _ => unreachable!("unsupported pixel format"),
        }

        x += x_inc;
        y += y_inc;
    }
}
