use crate::Array;
use crate::shape::Shape;
use std::iter::FusedIterator;
use std::ops::Range;

impl<T> IntoIterator for Array<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    /// Creates a consuming iterator that yields elements in the array.
    fn into_iter(self) -> Self::IntoIter {
        self.elements.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Array<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    /// Creates an iterator that yields references to values in the array.
    fn into_iter(self) -> Self::IntoIter {
        self.elements.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Array<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    /// Creates an iterator that yields mutable references to values in the array.
    fn into_iter(self) -> Self::IntoIter {
        self.elements.iter_mut()
    }
}

/// Iterator that yields multidimensional indices with a given array shape. Iterates indices by
/// storage order. (See [`array`](crate::array))
#[must_use]
#[derive(Clone)]
pub struct IndexIter {
    shape: Shape,
    /// The flat indices left to yield.
    range: Range<usize>,
}

impl IndexIter {
    /// Creates an iterator that yields indices of the given shape.
    pub fn new(shape: impl Into<Shape>) -> IndexIter {
        IndexIter::new_inner(shape.into())
    }

    /// Create an index iterator with the same shape as `array`.
    pub fn new_like<T>(other: &Array<T>) -> IndexIter {
        IndexIter::new_inner(other.shape.clone())
    }

    pub(super) fn new_inner(shape: Shape) -> IndexIter {
        let range = 0..shape.size();
        Self { shape, range }
    }

    pub(super) fn into_shape(self) -> Shape {
        self.shape
    }

    /// The multidimensional index at `flat_index`, which must be less than the shape's size.
    fn indices_at(&self, mut flat_index: usize) -> Box<[usize]> {
        let mut indices: Box<[usize]> = vec![0; self.shape.rank()].into();
        for i in (0..self.shape.rank()).rev() {
            indices[i] = flat_index % self.shape[i];
            flat_index /= self.shape[i];
        }
        indices
    }
}

impl Iterator for IndexIter {
    type Item = Box<[usize]>;

    fn next(&mut self) -> Option<Self::Item> {
        self.range.next().map(|i| self.indices_at(i))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.range.size_hint()
    }

    fn count(self) -> usize {
        self.range.len()
    }

    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.range.nth(n).map(|i| self.indices_at(i))
    }
}

impl DoubleEndedIterator for IndexIter {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.range.next_back().map(|i| self.indices_at(i))
    }

    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        self.range.nth_back(n).map(|i| self.indices_at(i))
    }
}

impl ExactSizeIterator for IndexIter {}

impl FusedIterator for IndexIter {}
