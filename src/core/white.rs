use crate::{math::vectors::*, permutationtable::NoiseHasher};

pub fn white_2d<NH>(point: Vector2<f64>, hasher: &NH) -> f64
where
    NH: NoiseHasher + ?Sized,
{
    let corner = (point + 0.5).floor_to_isize();
    hasher.hash(&corner.into_array()) as f64 / 255.0
}

pub fn white_3d<NH>(point: Vector3<f64>, hasher: &NH) -> f64
where
    NH: NoiseHasher + ?Sized,
{
    let corner = (point + 0.5).floor_to_isize();
    hasher.hash(&corner.into_array()) as f64 / 255.0
}

pub fn white_4d<NH>(point: Vector4<f64>, hasher: &NH) -> f64
where
    NH: NoiseHasher + ?Sized,
{
    let corner = (point + 0.5).floor_to_isize();
    hasher.hash(&corner.into_array()) as f64 / 255.0
}
