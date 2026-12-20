#![no_std]

pub mod body;
pub mod collision;
pub mod color;
pub mod draw;
pub mod input;
pub mod logger;
pub mod math;
pub mod memory;
pub mod model;
pub mod obj;
pub mod physics;
pub mod profiling;

use crate::color::Rgba;
use crate::draw::{draw_line, draw_rect};
use crate::input::Input;
use crate::math::{Rad, Vec3, wrap_angle_rad};
use crate::memory::MemoryArena;
use crate::model::Model;
use crate::obj::load_obj;

pub const PIXELS_PER_METER: usize = 50;

#[repr(C)]
#[derive(Default)]
pub struct State<'a> {
    initialized: bool,
    model: Model<'a>,
    rotation: [f32; 3],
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

pub fn update_and_render<'a>(
    state: &mut State<'a>,
    arena: &'a MemoryArena,
    mut buffer: Framebuffer,
    input: &Input,
) {
    if !state.initialized {
        state.model =
            load_obj(include_str!("../assets/cube.obj"), arena).expect("failed to load model");

        println!(
            "Loaded model: {} vertices, {} faces",
            state.model.vertices.len(),
            state.model.faces.len(),
        );

        state.initialized = true;
    }

    let bw = buffer.width();
    let bh = buffer.height();

    draw_rect(&mut buffer, 0, 0, bw, bh, Rgba::BLACK);

    let scale = 360.0;
    let cx = bw as f32 * 0.5;
    let cy = bh as f32 * 0.5;

    for (angle, speed) in state.rotation.iter_mut().zip([0.6, 0.9, 0.3]) {
        *angle = wrap_angle_rad(*angle + speed * input.dt);
    }

    let [rx, ry, rz] = state.rotation.map(Rad::new);

    let project = |mut vertex: Vec3| -> Option<(usize, usize)> {
        vertex.rotate_x(rx);
        vertex.rotate_y(ry);
        vertex.rotate_z(rz);

        let z = vertex.z() + 3.0;

        if z <= 0.0 {
            return None;
        }

        let x = cx + vertex.x() / z * scale;
        let y = cy - vertex.y() / z * scale;

        if !(0.0..bw as f32).contains(&x) || !(0.0..bh as f32).contains(&y) {
            return None;
        }

        Some((x as usize, y as usize))
    };

    for &face in state.model.faces {
        let [a, b, c] = face.map(|index| project(state.model.vertices[index]));

        for (start, end) in [(a, b), (b, c), (c, a)] {
            if let (Some((x0, y0)), Some((x1, y1))) = (start, end) {
                draw_line(&mut buffer, x0, y0, x1, y1, Rgba::GREEN);
            }
        }
    }
}
