use crate::math::Vec3;

#[derive(Default)]
pub struct Model<'a> {
    pub vertices: &'a [Vec3],
    pub faces: &'a [[usize; 3]],
}
