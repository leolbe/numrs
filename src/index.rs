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

