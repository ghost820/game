#![no_std]

pub mod body;
pub mod collision;
pub mod color;
pub mod draw;
pub mod logger;
pub mod math;
pub mod memory;
pub mod physics;
pub mod profiling;

use crate::color::Rgba;
use crate::draw::draw_rect;
use crate::math::Vec3;

pub const PIXELS_PER_METER: usize = 50;

#[repr(C)]
#[derive(Default)]
pub struct State {
    initialized: bool,
}

pub struct Framebuffer<'a> {
    width: usize,
    height: usize,
    bpp: usize,
    size: usize,
    byte_len: usize,
    data: &'a mut [u8],
}

impl<'a> Framebuffer<'a> {
    pub fn new(width: usize, height: usize, bpp: usize, data: &'a mut [u8]) -> Self {
        Self {
            width,
            height,
            bpp,
            size: width * height,
            byte_len: width * height * bpp,
            data,
        }
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn bpp(&self) -> usize {
        self.bpp
    }

    fn size(&self) -> usize {
        self.size
    }

    fn byte_len(&self) -> usize {
        self.byte_len
    }
}

pub fn update_and_render(state: &mut State, mut buffer: Framebuffer, dt: f32) {
    if !state.initialized {
        // ...

        state.initialized = true;
    }

    let bw = buffer.width();
    let bh = buffer.height();

    draw_rect(&mut buffer, 0, 0, bw, bh, Rgba::BLACK);

    let scale = 360.0;
    let cx = bw as f32 * 0.5;
    let cy = bh as f32 * 0.5;

    for xi in -4..=4 {
        for yi in -4..=4 {
            for zi in -4..=4 {
                let mut point = Vec3::new(xi as f32 * 0.25, yi as f32 * 0.25, zi as f32 * 0.25);

                point.addi_z(3.0);

                let x = cx + point.x() / point.z() * scale;
                let y = cy - point.y() / point.z() * scale;

                draw_rect(&mut buffer, x as usize, y as usize, 3, 3, Rgba::WHITE);
            }
        }
    }
}
