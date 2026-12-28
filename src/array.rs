use crate::array_like::{ArrayLike, ArrayLikeMut};
use crate::index::iter::IndexIter;
use crate::shape::Shape;
use std::mem::MaybeUninit;
use std::ops::{Index, IndexMut};

pub mod conversions;
#[cfg(feature = "num")]
pub mod num;

/// A multidimensional array type with elements of type `T`.
#[derive(Clone, Debug)]
pub struct Array<T> {
    elements: Box<[T]>,
    shape: Shape,
}

impl<T> Array<T> {
    /// Creates an array with a given shape where the elements are determined by their indices using
    /// `f`.
    pub fn from_fn<F: FnMut(Box<[usize]>) -> T>(shape: impl Into<Shape>, f: F) -> Array<T> {
        let shape = shape.into();

        let mut indices = IndexIter::new_inner(shape);
        let elements: Box<[T]> = indices.by_ref().map(f).collect();

        // move shape back out of iterator to avoid cloning
        let shape = indices.into_shape();
        Array::from_elements(elements, shape)
    }

    pub fn from_fn_index<F: FnMut(usize) -> T>(shape: impl Into<Shape>, f: F) -> Array<T> {
        let shape = shape.into();

        let elements: Box<[T]> = (0..shape.size()).map(f).collect();
        Array::from_elements(elements, shape)
    }

    /// Creates an array with a given shape where the elements are given by calling `f`.
    pub fn filled_with<F: FnMut() -> T>(shape: impl Into<Shape>, mut f: F) -> Array<T> {
        let shape = shape.into();
        let len = shape.iter().product();

        let elements: Box<[T]> = (0..len).by_ref().map(|_| f()).collect();
        Array::from_elements(elements, shape)
    }

    /// Creates an array with a shape like `other` and where the elements are given by calling `f`.
    pub fn filled_with_like<U, F: FnMut() -> T>(other: &Array<U>, f: F) -> Array<T> {
        Array::filled_with(other.shape.clone(), f)
    }

    /// Creates an array of uninitialized values with a given shape.
    pub fn uninit(shape: impl Into<Shape>) -> Array<MaybeUninit<T>> {
        Array::filled_with(shape, || MaybeUninit::uninit())
    }

    /// Creates an array of uninitialized values with a shape like `other`.
    pub fn uninit_like<U>(other: &Array<U>) -> Array<MaybeUninit<T>> {
        Array::uninit(other.shape.clone())
    }

    fn from_elements(elements: Box<[T]>, shape: impl Into<Shape>) -> Array<T> {
        Array {
            elements,
            shape: shape.into(),
        }
    }
}

impl<T: Clone> Array<T> {
    /// Creates an array with a given shape filled with `value`.
    pub fn filled(shape: impl Into<Shape>, value: &T) -> Array<T> {
        Array::filled_with(shape, || value.clone())
    }

    /// Creates an array with a shape like `other` filled with `value`.
    pub fn filled_like<U>(other: &Array<U>, value: &T) -> Array<T> {
        Array::filled(other.shape.clone(), value)
    }
}

impl<T> ArrayLike for Array<T> {
    type Item<'item>
        = &'item T
    where
        Self: 'item;

    fn shape(&self) -> Shape {
        self.shape.clone().into()
    }

    fn get(&self, index: usize) -> Self::Item<'_> {
        self.elements.get(index).expect("array index out of bounds")
    }

    fn rank(&self) -> usize {
        self.shape.rank()
    }

    fn size(&self) -> usize {
        self.elements.len()
    }

    fn iter(&self) -> impl DoubleEndedIterator<Item = Self::Item<'_>> + ExactSizeIterator {
        self.into_iter()
    }
}

impl<T> ArrayLikeMut for Array<T> {
    type ItemMut<'item>
        = &'item mut T
    where
        Self: 'item;

    fn get_mut(&mut self, index: usize) -> Self::ItemMut<'_> {
        self.elements
            .get_mut(index)
            .expect("array index out of bounds")
    }

    fn iter_mut(
        &mut self,
    ) -> impl DoubleEndedIterator<Item = Self::ItemMut<'_>> + ExactSizeIterator {
        self.into_iter()
    }
}

/// Panics on invalid indices
fn absolute_index(extent: usize, index: isize) -> usize {
    let extent = extent as isize;
    if index < -extent {
        panic!("negative array index out of bounds")
    } else if index < 0 {
        (extent + index) as usize
    } else if index < extent {
        index as usize
    } else {
        panic!("array out of bounds")
    }
}

impl<T> Index<isize> for Array<T> {
    type Output = T;

    /// Indexes an array by storage order. Negative indices are offset from the array's last
    /// element, e.g. `-1` corresponds to the last element.
    ///
    /// See the [`Index`] impl for `usize`.
    fn index(&self, index: isize) -> &Self::Output {
        self.get(absolute_index(self.size(), index))
    }
}

impl<T> IndexMut<isize> for Array<T> {
    /// Indexes an array by storage order, returning a mutable reference. Negative indices are
    /// offset from the array's last element, e.g. `-1` corresponds to the last element.
    ///
    /// See the [`Index`] impl for `usize`.
    fn index_mut(&mut self, index: isize) -> &mut Self::Output {
        self.get_mut(absolute_index(self.size(), index))
    }
}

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
