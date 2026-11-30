pub use self::{
    cache::*, combiners::*, generators::*, modifiers::*, selectors::*, transformers::*,
};
use alloc::boxed::Box;

mod cache;
mod combiners;
mod generators;
mod modifiers;
mod selectors;
mod transformers;

/// Base trait for noise functions.
///
/// A noise function is a object that calculates and outputs a value given a
/// n-Dimensional input value, where n is (2,3,4).
///
/// Each type of noise function uses a specific method to calculate an output
/// value. Some of these methods include:
///
/// * Calculating a value using a coherent-noise function or some other
///     mathematical function.
/// * Mathematically changing the output value from another noise function
///     in various ways.
/// * Combining the output values from two noise functions in various ways.
pub trait NoiseFn<T, const DIM: usize> {
    fn get(&self, point: [T; DIM]) -> f64;
}

pub trait NoiseFn2<T> {
    fn getc(&self, x: T, y: T) -> f64;
}

pub trait NoiseFn3<T> {
    fn getc(&self, x: T, y: T, z: T) -> f64;
}

pub trait NoiseFn4<T> {
    fn getc(&self, x: T, y: T, z: T, w: T) -> f64;
}

impl<T, M, const DIM: usize> NoiseFn<T, DIM> for &M
where
    M: NoiseFn<T, DIM> + ?Sized,
{
    #[inline]
    fn get(&self, point: [T; DIM]) -> f64 {
        M::get(*self, point)
    }
}

impl<T, M, const DIM: usize> NoiseFn<T, DIM> for Box<M>
where
    M: NoiseFn<T, DIM> + ?Sized,
{
    #[inline]
    fn get(&self, point: [T; DIM]) -> f64 {
        M::get(self, point)
    }
}

impl<T, M> NoiseFn2<T> for M
where
    M: NoiseFn<T, 2> + ?Sized,
{
    #[inline]
    fn getc(&self, x: T, y: T) -> f64 {
        M::get(self, [x, y])
    }
}

impl<T, M> NoiseFn3<T> for M
where
    M: NoiseFn<T, 3> + ?Sized,
{
    #[inline]
    fn getc(&self, x: T, y: T, z: T) -> f64 {
        M::get(self, [x, y, z])
    }
}

impl<T, M> NoiseFn4<T> for M
where
    M: NoiseFn<T, 4> + ?Sized,
{
    #[inline]
    fn getc(&self, x: T, y: T, z: T, w: T) -> f64 {
        M::get(self, [x, y, z, w])
    }
}

/// Trait for functions that require a seed before generating their values
pub trait Seedable {
    /// Set the seed for the function implementing the `Seedable` trait
    fn set_seed(self, seed: u32) -> Self;

    /// Getter to retrieve the seed from the function
    fn seed(&self) -> u32;
}
