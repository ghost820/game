use core::f32::consts::TAU;
use core::ops::{Index, IndexMut};

use libm::cosf as cos;
use libm::sinf as sin;
use libm::sqrtf as sqrt;

#[repr(transparent)]
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Rad(f32);

impl Rad {
    pub const fn new(value: f32) -> Self {
        debug_assert!(value >= 0.0 && value < TAU);

        Self(value)
    }

    pub const fn raw(self) -> f32 {
        self.0
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);

    pub const fn new(x: f32, y: f32) -> Self {
        debug_assert!(x.is_finite());
        debug_assert!(y.is_finite());

        Self { x, y }
    }

    pub fn from_dir_mag(dir: Self, mag: f32) -> Self {
        dir.normalized().scaled(mag)
    }

    pub const fn x(self) -> f32 {
        self.x
    }

    pub const fn y(self) -> f32 {
        self.y
    }

    pub const fn approx_eq(self, other: Self) -> bool {
        const EPSILON: f32 = 1e-5;

        (self.x - other.x).abs() <= EPSILON && (self.y - other.y).abs() <= EPSILON
    }

    pub const fn approx_neq(self, other: Self) -> bool {
        !self.approx_eq(other)
    }

    pub fn mag(self) -> f32 {
        let result = sqrt(self.x * self.x + self.y * self.y);

        debug_assert!(result.is_finite());

        result
    }

    pub const fn mag_sq(self) -> f32 {
        let result = self.x * self.x + self.y * self.y;

        debug_assert!(result.is_finite());

        result
    }

    pub fn normal(self) -> Self {
        Self::new(self.y, -self.x).normalized()
    }

    pub const fn dot(self, other: Self) -> f32 {
        let result = self.x * other.x + self.y * other.y;

        debug_assert!(result.is_finite());

        result
    }

    pub const fn cross(self, other: Self) -> f32 {
        let result = self.x * other.y - self.y * other.x;

        debug_assert!(result.is_finite());

        result
    }

    pub fn normalize(&mut self) {
        let mag = self.mag();

        debug_assert!(mag > 0.0);

        self.x /= mag;
        self.y /= mag;
    }

    pub fn normalized(self) -> Self {
        let mut result = self;

        result.normalize();

        result
    }

    pub const fn addi(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub const fn addi_xy(&mut self, x: f32, y: f32) {
        self.x += x;
        self.y += y;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub const fn addi_x(&mut self, x: f32) {
        self.x += x;

        debug_assert!(self.x.is_finite());
    }

    pub const fn addi_y(&mut self, y: f32) {
        self.y += y;

        debug_assert!(self.y.is_finite());
    }

    pub const fn add(self, other: Self) -> Self {
        let mut result = self;

        result.addi(other);

        result
    }

    pub const fn add_xy(self, x: f32, y: f32) -> Self {
        let mut result = self;

        result.addi_xy(x, y);

        result
    }

    pub const fn add_x(self, x: f32) -> Self {
        let mut result = self;

        result.addi_x(x);

        result
    }

    pub const fn add_y(self, y: f32) -> Self {
        let mut result = self;

        result.addi_y(y);

        result
    }

    pub const fn subi(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub const fn subi_xy(&mut self, x: f32, y: f32) {
        self.x -= x;
        self.y -= y;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub const fn subi_x(&mut self, x: f32) {
        self.x -= x;

        debug_assert!(self.x.is_finite());
    }

    pub const fn subi_y(&mut self, y: f32) {
        self.y -= y;

        debug_assert!(self.y.is_finite());
    }

    pub const fn sub(self, other: Self) -> Self {
        let mut result = self;

        result.subi(other);

        result
    }

    pub const fn sub_xy(self, x: f32, y: f32) -> Self {
        let mut result = self;

        result.subi_xy(x, y);

        result
    }

    pub const fn sub_x(self, x: f32) -> Self {
        let mut result = self;

        result.subi_x(x);

        result
    }

    pub const fn sub_y(self, y: f32) -> Self {
        let mut result = self;

        result.subi_y(y);

        result
    }

    pub const fn negate(&mut self) {
        self.scale(-1.0);
    }

    pub const fn negated(self) -> Self {
        self.scaled(-1.0)
    }

    pub const fn scale(&mut self, value: f32) {
        self.x *= value;
        self.y *= value;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub const fn scaled(self, value: f32) -> Self {
        let mut result = self;

        result.scale(value);

        result
    }

    pub fn rotate(&mut self, value: Rad) {
        let x = self.x;
        let y = self.y;
        let angle = value.raw();
        let sinv = sin(angle);
        let cosv = cos(angle);

        self.x = x * cosv - y * sinv;
        self.y = x * sinv + y * cosv;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub fn rotated(self, value: Rad) -> Self {
        let mut result = self;

        result.rotate(value);

        result
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        debug_assert!(x.is_finite());
        debug_assert!(y.is_finite());
        debug_assert!(z.is_finite());

        Self { x, y, z }
    }

    pub fn from_dir_mag(dir: Self, mag: f32) -> Self {
        dir.normalized().scaled(mag)
    }

    pub const fn x(self) -> f32 {
        self.x
    }

    pub const fn y(self) -> f32 {
        self.y
    }

    pub const fn z(self) -> f32 {
        self.z
    }

    pub const fn approx_eq(self, other: Self) -> bool {
        const EPSILON: f32 = 1e-5;

        (self.x - other.x).abs() <= EPSILON
            && (self.y - other.y).abs() <= EPSILON
            && (self.z - other.z).abs() <= EPSILON
    }

    pub const fn approx_neq(self, other: Self) -> bool {
        !self.approx_eq(other)
    }

    pub fn mag(self) -> f32 {
        let result = sqrt(self.x * self.x + self.y * self.y + self.z * self.z);

        debug_assert!(result.is_finite());

        result
    }

    pub const fn mag_sq(self) -> f32 {
        let result = self.x * self.x + self.y * self.y + self.z * self.z;

        debug_assert!(result.is_finite());

        result
    }

    pub const fn dot(self, other: Self) -> f32 {
        let result = self.x * other.x + self.y * other.y + self.z * other.z;

        debug_assert!(result.is_finite());

        result
    }

    pub const fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn normalize(&mut self) {
        let mag = self.mag();

        debug_assert!(mag > 0.0);

        self.x /= mag;
        self.y /= mag;
        self.z /= mag;
    }

    pub fn normalized(self) -> Self {
        let mut result = self;

        result.normalize();

        result
    }

    pub const fn addi(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;

        debug_assert!(self.x.is_finite() && self.y.is_finite() && self.z.is_finite());
    }

    pub const fn addi_xyz(&mut self, x: f32, y: f32, z: f32) {
        self.x += x;
        self.y += y;
        self.z += z;

        debug_assert!(self.x.is_finite() && self.y.is_finite() && self.z.is_finite());
    }

    pub const fn addi_x(&mut self, x: f32) {
        self.x += x;

        debug_assert!(self.x.is_finite());
    }

    pub const fn addi_y(&mut self, y: f32) {
        self.y += y;

        debug_assert!(self.y.is_finite());
    }

    pub const fn addi_z(&mut self, z: f32) {
        self.z += z;

        debug_assert!(self.z.is_finite());
    }

    pub const fn add(self, other: Self) -> Self {
        let mut result = self;

        result.addi(other);

        result
    }

    pub const fn add_xyz(self, x: f32, y: f32, z: f32) -> Self {
        let mut result = self;

        result.addi_xyz(x, y, z);

        result
    }

    pub const fn add_x(self, x: f32) -> Self {
        let mut result = self;

        result.addi_x(x);

        result
    }

    pub const fn add_y(self, y: f32) -> Self {
        let mut result = self;

        result.addi_y(y);

        result
    }

    pub const fn add_z(self, z: f32) -> Self {
        let mut result = self;

        result.addi_z(z);

        result
    }

    pub const fn subi(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;

        debug_assert!(self.x.is_finite() && self.y.is_finite() && self.z.is_finite());
    }

    pub const fn subi_xyz(&mut self, x: f32, y: f32, z: f32) {
        self.x -= x;
        self.y -= y;
        self.z -= z;

        debug_assert!(self.x.is_finite() && self.y.is_finite() && self.z.is_finite());
    }

    pub const fn subi_x(&mut self, x: f32) {
        self.x -= x;

        debug_assert!(self.x.is_finite());
    }

    pub const fn subi_y(&mut self, y: f32) {
        self.y -= y;

        debug_assert!(self.y.is_finite());
    }

    pub const fn subi_z(&mut self, z: f32) {
        self.z -= z;

        debug_assert!(self.z.is_finite());
    }

    pub const fn sub(self, other: Self) -> Self {
        let mut result = self;

        result.subi(other);

        result
    }

    pub const fn sub_xyz(self, x: f32, y: f32, z: f32) -> Self {
        let mut result = self;

        result.subi_xyz(x, y, z);

        result
    }

    pub const fn sub_x(self, x: f32) -> Self {
        let mut result = self;

        result.subi_x(x);

        result
    }

    pub const fn sub_y(self, y: f32) -> Self {
        let mut result = self;

        result.subi_y(y);

        result
    }

    pub const fn sub_z(self, z: f32) -> Self {
        let mut result = self;

        result.subi_z(z);

        result
    }

    pub const fn negate(&mut self) {
        self.scale(-1.0);
    }

    pub const fn negated(self) -> Self {
        self.scaled(-1.0)
    }

    pub const fn scale(&mut self, value: f32) {
        self.x *= value;
        self.y *= value;
        self.z *= value;

        debug_assert!(self.x.is_finite() && self.y.is_finite() && self.z.is_finite());
    }

    pub const fn scaled(self, value: f32) -> Self {
        let mut result = self;

        result.scale(value);

        result
    }

    pub fn rotate_x(&mut self, value: Rad) {
        let y = self.y;
        let z = self.z;
        let angle = value.raw();
        let sinv = sin(angle);
        let cosv = cos(angle);

        self.y = y * cosv - z * sinv;
        self.z = y * sinv + z * cosv;

        debug_assert!(self.y.is_finite() && self.z.is_finite());
    }

    pub fn rotate_y(&mut self, value: Rad) {
        let x = self.x;
        let z = self.z;
        let angle = value.raw();
        let sinv = sin(angle);
        let cosv = cos(angle);

        self.x = x * cosv + z * sinv;
        self.z = -x * sinv + z * cosv;

        debug_assert!(self.x.is_finite() && self.z.is_finite());
    }

    pub fn rotate_z(&mut self, value: Rad) {
        let x = self.x;
        let y = self.y;
        let angle = value.raw();
        let sinv = sin(angle);
        let cosv = cos(angle);

        self.x = x * cosv - y * sinv;
        self.y = x * sinv + y * cosv;

        debug_assert!(self.x.is_finite() && self.y.is_finite());
    }

    pub fn rotated_x(self, value: Rad) -> Self {
        let mut result = self;

        result.rotate_x(value);

        result
    }

    pub fn rotated_y(self, value: Rad) -> Self {
        let mut result = self;

        result.rotate_y(value);

        result
    }

    pub fn rotated_z(self, value: Rad) -> Self {
        let mut result = self;

        result.rotate_z(value);

        result
    }
}

impl From<Vec4> for Vec3 {
    #[inline]
    fn from(v: Vec4) -> Self {
        Self {
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct Vec4 {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

impl Vec4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        debug_assert!(x.is_finite());
        debug_assert!(y.is_finite());
        debug_assert!(z.is_finite());
        debug_assert!(w.is_finite());

        Self { x, y, z, w }
    }
}

impl From<Vec3> for Vec4 {
    #[inline]
    fn from(v: Vec3) -> Self {
        Self {
            x: v.x,
            y: v.y,
            z: v.z,
            w: 1.0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct Mat4([[f32; 4]; 4]);

impl Mat4 {
    pub const ZERO: Self = Self([[0.0; 4]; 4]);

    pub const IDENTITY: Self = Self([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);

    pub const fn new(data: [[f32; 4]; 4]) -> Self {
        Self(data)
    }

    pub const fn from_translation(x: f32, y: f32, z: f32) -> Self {
        debug_assert!(x.is_finite());
        debug_assert!(y.is_finite());
        debug_assert!(z.is_finite());

        #[rustfmt::skip]
        let m = [
            [1.0, 0.0, 0.0,   x],
            [0.0, 1.0, 0.0,   y],
            [0.0, 0.0, 1.0,   z],
            [0.0, 0.0, 0.0, 1.0],
        ];
        Self(m)
    }

    pub fn from_rot_x(value: Rad) -> Self {
        let s = sin(value.raw());
        let c = cos(value.raw());

        #[rustfmt::skip]
        let m = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, c,  -s,   0.0],
            [0.0, s,   c,   0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        Self(m)
    }

    pub fn from_rot_y(value: Rad) -> Self {
        let s = sin(value.raw());
        let c = cos(value.raw());

        #[rustfmt::skip]
        let m = [
            [c,   0.0, s,   0.0],
            [0.0, 1.0, 0.0, 0.0],
            [-s,  0.0, c,   0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        Self(m)
    }

    pub fn from_rot_z(value: Rad) -> Self {
        let s = sin(value.raw());
        let c = cos(value.raw());

        #[rustfmt::skip]
        let m = [
            [c,  -s,   0.0, 0.0],
            [s,   c,   0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        Self(m)
    }

    pub const fn from_scale(x: f32, y: f32, z: f32) -> Self {
        debug_assert!(x.is_finite());
        debug_assert!(y.is_finite());
        debug_assert!(z.is_finite());

        #[rustfmt::skip]
        let m = [
            [x,   0.0, 0.0, 0.0],
            [0.0, y,   0.0, 0.0],
            [0.0, 0.0, z,   0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        Self(m)
    }

    pub const fn from_uniform_scale(v: f32) -> Self {
        Self::from_scale(v, v, v)
    }

    pub const fn is_finite(self) -> bool {
        let mut r = 0;

        while r < 4 {
            let mut c = 0;

            while c < 4 {
                if !self.0[r][c].is_finite() {
                    return false;
                }

                c += 1;
            }

            r += 1;
        }

        true
    }

    pub const fn muli(&mut self, other: Self) {
        *self = self.mul(other);
    }

    pub const fn mul(self, other: Self) -> Self {
        let a = self.0;
        let b = other.0;

        let result = Self([
            [
                a[0][0] * b[0][0] + a[0][1] * b[1][0] + a[0][2] * b[2][0] + a[0][3] * b[3][0],
                a[0][0] * b[0][1] + a[0][1] * b[1][1] + a[0][2] * b[2][1] + a[0][3] * b[3][1],
                a[0][0] * b[0][2] + a[0][1] * b[1][2] + a[0][2] * b[2][2] + a[0][3] * b[3][2],
                a[0][0] * b[0][3] + a[0][1] * b[1][3] + a[0][2] * b[2][3] + a[0][3] * b[3][3],
            ],
            [
                a[1][0] * b[0][0] + a[1][1] * b[1][0] + a[1][2] * b[2][0] + a[1][3] * b[3][0],
                a[1][0] * b[0][1] + a[1][1] * b[1][1] + a[1][2] * b[2][1] + a[1][3] * b[3][1],
                a[1][0] * b[0][2] + a[1][1] * b[1][2] + a[1][2] * b[2][2] + a[1][3] * b[3][2],
                a[1][0] * b[0][3] + a[1][1] * b[1][3] + a[1][2] * b[2][3] + a[1][3] * b[3][3],
            ],
            [
                a[2][0] * b[0][0] + a[2][1] * b[1][0] + a[2][2] * b[2][0] + a[2][3] * b[3][0],
                a[2][0] * b[0][1] + a[2][1] * b[1][1] + a[2][2] * b[2][1] + a[2][3] * b[3][1],
                a[2][0] * b[0][2] + a[2][1] * b[1][2] + a[2][2] * b[2][2] + a[2][3] * b[3][2],
                a[2][0] * b[0][3] + a[2][1] * b[1][3] + a[2][2] * b[2][3] + a[2][3] * b[3][3],
            ],
            [
                a[3][0] * b[0][0] + a[3][1] * b[1][0] + a[3][2] * b[2][0] + a[3][3] * b[3][0],
                a[3][0] * b[0][1] + a[3][1] * b[1][1] + a[3][2] * b[2][1] + a[3][3] * b[3][1],
                a[3][0] * b[0][2] + a[3][1] * b[1][2] + a[3][2] * b[2][2] + a[3][3] * b[3][2],
                a[3][0] * b[0][3] + a[3][1] * b[1][3] + a[3][2] * b[2][3] + a[3][3] * b[3][3],
            ],
        ]);

        debug_assert!(result.is_finite());

        result
    }

    pub const fn mulv4(self, v: Vec4) -> Vec4 {
        Vec4::new(
            self.0[0][0] * v.x + self.0[0][1] * v.y + self.0[0][2] * v.z + self.0[0][3] * v.w,
            self.0[1][0] * v.x + self.0[1][1] * v.y + self.0[1][2] * v.z + self.0[1][3] * v.w,
            self.0[2][0] * v.x + self.0[2][1] * v.y + self.0[2][2] * v.z + self.0[2][3] * v.w,
            self.0[3][0] * v.x + self.0[3][1] * v.y + self.0[3][2] * v.z + self.0[3][3] * v.w,
        )
    }
}

impl Index<usize> for Mat4 {
    type Output = [f32; 4];

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl IndexMut<usize> for Mat4 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

pub fn wrap_angle_rad(angle: f32) -> f32 {
    let angle = libm::fmodf(angle, TAU);

    if angle < 0.0 { angle + TAU } else { angle }
}
