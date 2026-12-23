use crate::Array;
use crate::array::shape::Shape;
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
    fn len(&self) -> usize {
        self.shape().len()
    }

    // Create an array with the elements of `self`.
    fn to_array(&self) -> Array<Self::Item<'_>> {
        Array::from_fn_index(self.shape(), |i| self.get(i))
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

    fn assign_from<'a, A: ArrayLike + 'a>(&mut self, other: &'a A)
    where
        for<'this> Self::ItemMut<'this>: DerefMut<Target = A::Item<'a>>,
    {
        let shape = self.shape();
        // todo implement broadcasting
        assert_eq!(&shape, &other.shape(), "shape mismatch");

        for i in 0..shape.len() {
            *self.get_mut(i) = other.get(i);
        }
    }
}
