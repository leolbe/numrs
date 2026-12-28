use crate::Array;
use crate::index::MultiIndex;
use crate::index::iter::IndexIter;
use crate::shape::Shape;
use std::assert_eq;
use std::ops::DerefMut;

pub mod elementwise;
mod macros;
pub mod ops;

pub trait ArrayLike {
    type Item<'item>
    where
        Self: 'item;

    /// The shape of the array-like object, which determines the extent of each dimension.
    fn shape(&self) -> Shape;

    /// Indexes an array-like object by storage order, traversing dimensions in reverse order. For
    /// 2D arrays, this is the same as row-major order.
    ///
    /// # Panics
    ///
    /// May panic if and only if `index` is out of range for the shape given by `Self::shape`.
    ///
    /// # Examples
    ///
    /// ```
    /// use numrs::Array;
    ///
    /// let a: Array<usize> = Array::from([
    ///     [[0, 1, 2], [3, 4, 5]],
    ///     [[6, 7, 8], [9, 10, 11]]
    /// ]);
    ///
    /// assert_eq!(a[7], 7);
    /// ```
    fn get(&self, index: usize) -> Self::Item<'_>;

    /// The number of dimensions.
    fn rank(&self) -> usize {
        self.shape().rank()
    }

    /// The total number of elements.
    fn size(&self) -> usize {
        self.shape().size()
    }

    // Create an array with the elements of `self`.
    fn to_array(&self) -> Array<Self::Item<'_>> {
        Array::from_fn_index(self.shape(), |i| self.get(i))
    }

    fn iter(&self) -> impl DoubleEndedIterator<Item = Self::Item<'_>> + ExactSizeIterator {
        (0..self.size()).map(|i| self.get(i))
    }

    fn into_enumerate(
        self,
    ) -> impl DoubleEndedIterator<Item = (MultiIndex, <Self as IntoIterator>::Item)> + ExactSizeIterator
    where
        Self: Sized + IntoIterator,
        Self::IntoIter: DoubleEndedIterator + ExactSizeIterator,
    {
        IndexIter::new(self.shape()).zip(self.into_iter())
    }

    fn enumerate(
        &self,
    ) -> impl DoubleEndedIterator<Item = (MultiIndex, Self::Item<'_>)> + ExactSizeIterator {
        IndexIter::new(self.shape()).zip(self.iter())
    }
}

pub trait ArrayLikeMut: ArrayLike {
    type ItemMut<'item>
    where
        Self: 'item;

    /// Indexes an array-like object by storage order, returning a mutable reference.
    ///
    /// See [`ArrayLike::get`].
    fn get_mut(&mut self, index: usize) -> Self::ItemMut<'_>;

    fn iter_mut(
        &mut self,
    ) -> impl DoubleEndedIterator<Item = Self::ItemMut<'_>> + ExactSizeIterator;

    fn assign_from<'a, A: ArrayLike + 'a>(&mut self, other: &'a A)
    where
        for<'this> Self::ItemMut<'this>: DerefMut<Target = A::Item<'a>>,
    {
        let shape = self.shape();
        // todo implement broadcasting
        assert_eq!(&shape, &other.shape(), "shape mismatch");

        for i in 0..shape.size() {
            *self.get_mut(i) = other.get(i);
        }
    }

    fn enumerate_mut(
        &mut self,
    ) -> impl DoubleEndedIterator<Item = (MultiIndex, Self::ItemMut<'_>)> + ExactSizeIterator
    {
        IndexIter::new(self.shape()).zip(self.iter_mut())
    }
}
