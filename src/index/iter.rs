use crate::array_like::ArrayLike;
use crate::index::MultiIndex;
use crate::shape::Shape;
use std::iter::FusedIterator;
use std::ops::Range;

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
    pub fn new_like<A: ArrayLike>(other: &A) -> IndexIter {
        IndexIter::new_inner(other.shape())
    }

    pub(crate) fn new_inner(shape: Shape) -> IndexIter {
        let range = 0..shape.size();
        Self { shape, range }
    }

    pub(crate) fn into_shape(self) -> Shape {
        self.shape
    }

    /// The multidimensional index at `flat_index`, which must be less than the shape's size.
    fn indices_at(&self, mut flat_index: usize) -> MultiIndex {
        let mut indices: Box<[usize]> = vec![0; self.shape.rank()].into();
        for i in (0..self.shape.rank()).rev() {
            indices[i] = flat_index % self.shape[i];
            flat_index /= self.shape[i];
        }
        indices.into()
    }
}

impl Iterator for IndexIter {
    type Item = MultiIndex;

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
