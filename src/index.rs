use std::ops::{Index, IndexMut};

pub mod iter;

pub trait FlatIndex {
    /// Converts `self` into a flat index, given a size
    fn flat_index(self, size: usize) -> usize;
}

impl FlatIndex for usize {
    /// Identity operation for `usize`.
    fn flat_index(self, size: usize) -> usize {
        assert!(self < size, "index out of bounds");
        self
    }
}

impl FlatIndex for isize {
    /// Negative indices are offset from the end of the array
    fn flat_index(self, size: usize) -> usize {
        let index = if self >= 0 {
            self as usize
        } else {
            (size as isize + self) as usize
        };
        index.flat_index(size)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct MultiIndex {
    indices: Box<[usize]>,
}

impl MultiIndex {
    pub(crate) fn into_indices(self) -> Box<[usize]> {
        self.indices
    }
}

impl<const N: usize> From<[usize; N]> for MultiIndex {
    fn from(value: [usize; N]) -> MultiIndex {
        MultiIndex {
            indices: value.into(),
        }
    }
}

impl From<Box<[usize]>> for MultiIndex {
    fn from(value: Box<[usize]>) -> MultiIndex {
        MultiIndex {
            indices: value.into(),
        }
    }
}

impl From<&[usize]> for MultiIndex {
    fn from(value: &[usize]) -> MultiIndex {
        MultiIndex {
            indices: value.into(),
        }
    }
}

impl From<Vec<usize>> for MultiIndex {
    fn from(value: Vec<usize>) -> MultiIndex {
        MultiIndex {
            indices: value.into(),
        }
    }
}

impl From<usize> for MultiIndex {
    /// Converts `value` to a single-component index.
    fn from(value: usize) -> MultiIndex {
        MultiIndex {
            indices: vec![value].into(),
        }
    }
}

impl AsRef<[usize]> for MultiIndex {
    fn as_ref(&self) -> &[usize] {
        &self.indices
    }
}

impl<I: FlatIndex> Index<I> for MultiIndex {
    type Output = usize;

    fn index(&self, index: I) -> &Self::Output {
        &self.indices[index.flat_index(self.indices.len())]
    }
}

impl<I: FlatIndex> IndexMut<I> for MultiIndex {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.indices[index.flat_index(self.indices.len())]
    }
}
