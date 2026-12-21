use crate::Array;
use crate::array::shape::Shape;
use std::ops::Add;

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

pub struct AddExpr<A, B> {
    lhs: A,
    rhs: B,
}

impl<A, B, T, U> AddExpr<A, B>
where
    A: Expr<Item = T>,
    B: Expr<Item = U>,
{
    pub fn new(lhs: A, rhs: B) -> Self {
        // todo: relax this condition and allow broadcasting
        assert_eq!(lhs.shape(), rhs.shape());
        Self { lhs, rhs }
    }
}

impl<A, B, T, U> Expr for AddExpr<A, B>
where
    T: Add<U>,
    A: Expr<Item = T>,
    B: Expr<Item = U>,
{
    type Item = T::Output;

    fn shape(&self) -> Shape {
        self.lhs.shape()
    }

    fn get(&mut self, index: usize) -> T::Output {
        T::add(self.lhs.get(index), self.rhs.get(index))
    }
}

impl<'a, T, B> Add<B> for ArrayExpr<'a, T>
where
    T: Add<B::Item>,
    B: Expr,
{
    type Output = AddExpr<ArrayExpr<'a, T>, B>;

    fn add(self, rhs: B) -> Self::Output {
        AddExpr { lhs: self, rhs }
    }
}

impl<A, B, C> Add<C> for AddExpr<A, B>
where
    C: Expr,
{
    type Output = AddExpr<AddExpr<A, B>, C>;

    fn add(self, rhs: C) -> Self::Output {
        AddExpr { lhs: self, rhs }
    }
}
