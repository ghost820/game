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
