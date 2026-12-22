pub mod elementwise;
pub mod macros;
pub mod ops;

use crate::array::shape::Shape;
use crate::{Array, impl_expr_ops};

pub trait Expr {
    type Item;

    fn shape(&self) -> Shape;

    /// Get the element at flat index `index`.
    ///
    /// # Panics
    ///
    /// May panic if and only if `index` is out of range for the shape given by `Self::shape`.
    fn get(&mut self, index: usize) -> Self::Item;

    /// Collect all elements into an array.
    fn collect(&mut self) -> Array<Self::Item> {
        Array::from_fn_index(self.shape(), |i| self.get(i))
    }
}

#[derive(Copy, Clone, Debug)]
pub struct ArrayExpr<'a, T> {
    array: &'a Array<T>,
}

impl<T> Array<T> {
    pub fn expr(&self) -> ArrayExpr<'_, T> {
        ArrayExpr { array: self }
    }
}

impl<'a, T> Expr for ArrayExpr<'a, T> {
    type Item = &'a T;
    fn shape(&self) -> Shape {
        self.array.shape.clone()
    }

    fn get(&mut self, index: usize) -> &'a T {
        &self.array[index]
    }
}

impl_expr_ops! { ArrayExpr<'a, T> }
