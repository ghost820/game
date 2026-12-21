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
use crate::draw::{draw_filled_triangle, draw_line, draw_rect};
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
    data: &'a mut [u32],
}

impl<'a> Framebuffer<'a> {
    pub fn new(width: usize, height: usize, data: &'a mut [u32]) -> Self {
        Self {
            width,
            height,
            data,
        }
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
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

    let transform = |mut vertex: Vec3| -> Vec3 {
        vertex.rotate_x(rx);
        vertex.rotate_y(ry);
        vertex.rotate_z(rz);
        vertex.addi_z(3.0);

        vertex
    };

    let project = |vertex: Vec3| -> Option<(usize, usize)> {
        let z = vertex.z();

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

    let triangles = state.model.faces.iter().filter_map(|&face| {
        let [a, b, c] = face.map(|index| transform(state.model.vertices[index]));

        let ab = b.sub(a);
        let ac = c.sub(a);

        let normal = ab.cross(ac);
        let camera_ray = Vec3::ZERO.sub(a);

        if normal.dot(camera_ray) <= 0.0 {
            return None;
        }

        let [a, b, c] = [a, b, c].map(project);

        Some([a?, b?, c?])
    });

    for [(x0, y0), (x1, y1), (x2, y2)] in triangles.clone() {
        draw_filled_triangle(&mut buffer, x0, y0, x1, y1, x2, y2, Rgba::WHITE);
    }

    for [a, b, c] in triangles {
        for ((x0, y0), (x1, y1)) in [(a, b), (b, c), (c, a)] {
            draw_line(&mut buffer, x0, y0, x1, y1, Rgba::BLACK);
        }
    }
}
