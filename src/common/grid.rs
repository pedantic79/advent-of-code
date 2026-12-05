//! A row-major 2D grid over one flat buffer.
//!
//! Rows sit `stride` cells apart. A grid parsed with [`Grid::from_bytes`]
//! borrows the input and keeps each row's newline, so `stride == width + 1`
//! and parsing allocates nothing. Grids built with [`Grid::new`] or
//! [`Grid::map`] are compact (`stride == width`). The cells between `width`
//! and `stride` are never yielded by row, column, or position accessors.

use std::{
    fmt,
    ops::{Deref, DerefMut, Index, IndexMut},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<S = Vec<u8>> {
    data: S,
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> Grid<&'a [u8]> {
    /// Borrows newline-separated rows of equal width; a trailing newline is
    /// optional.
    ///
    /// # Panics
    ///
    /// If the input length does not match rows of the first row's width.
    pub fn from_bytes(input: &'a [u8]) -> Self {
        if input.is_empty() {
            return Self {
                data: input,
                width: 0,
                height: 0,
                stride: 1,
            };
        }

        let width = input
            .iter()
            .position(|&b| b == b'\n')
            .unwrap_or(input.len());
        let stride = width + 1;
        // Without a trailing newline the last row is one byte short.
        let height = input.len().div_ceil(stride);
        assert!(
            input.len() == height * stride || input.len() + 1 == height * stride,
            "rows must all be {width} bytes wide"
        );
        debug_assert!(
            (1..=height)
                .map(|r| r * stride - 1)
                .all(|i| input.get(i).is_none_or(|&b| b == b'\n')),
            "rows must all be {width} bytes wide"
        );

        Self {
            data: input,
            width,
            height,
            stride,
        }
    }
}

impl<T: Clone> Grid<Vec<T>> {
    /// A compact `width` x `height` grid with every cell set to `value`.
    pub fn new(width: usize, height: usize, value: T) -> Self {
        Self {
            data: vec![value; width * height],
            width,
            height,
            stride: width,
        }
    }
}

impl<T, S: Deref<Target = [T]>> Grid<S> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Distance between the starts of adjacent rows in [`Self::data`].
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// The backing buffer, including any cells past `width` in each row.
    pub fn data(&self) -> &[T] {
        &self.data
    }

    pub fn contains(&self, r: usize, c: usize) -> bool {
        r < self.height && c < self.width
    }

    /// Index of `(r, c)` in [`Self::data`].
    pub fn idx(&self, r: usize, c: usize) -> usize {
        r * self.stride + c
    }

    /// `(r, c)` of an index into [`Self::data`].
    pub fn pos(&self, idx: usize) -> (usize, usize) {
        (idx / self.stride, idx % self.stride)
    }

    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        if self.contains(r, c) {
            self.data.get(self.idx(r, c))
        } else {
            None
        }
    }

    /// Like [`Self::get`], but negative coordinates are out of bounds.
    pub fn get_signed(&self, r: isize, c: isize) -> Option<&T> {
        // A negative value wraps to above any valid row or column.
        self.get(r as usize, c as usize)
    }

    pub fn row(&self, r: usize) -> &[T] {
        assert!(r < self.height, "row {r} out of bounds");
        let start = r * self.stride;
        &self.data[start..start + self.width]
    }

    pub fn rows<'a>(&'a self) -> impl DoubleEndedIterator<Item = &'a [T]> + ExactSizeIterator
    where
        T: 'a,
    {
        (0..self.height).map(|r| self.row(r))
    }

    /// Column `c`, top to bottom.
    pub fn col<'a>(&'a self, c: usize) -> impl DoubleEndedIterator<Item = &'a T> + ExactSizeIterator
    where
        T: 'a,
    {
        assert!(c < self.width, "column {c} out of bounds");
        // `c < width <= stride` leaves exactly `height` cells, whether or not
        // the last row has its trailing gap.
        self.data
            .get(c..)
            .unwrap_or_default()
            .iter()
            .step_by(self.stride)
    }

    pub fn cols<'a>(
        &'a self,
    ) -> impl DoubleEndedIterator<Item = impl DoubleEndedIterator<Item = &'a T> + ExactSizeIterator>
    + ExactSizeIterator
    where
        T: 'a,
    {
        (0..self.width).map(|c| self.col(c))
    }

    /// Every `(r, c, cell)` in row-major order.
    pub fn cells<'a>(&'a self) -> impl Iterator<Item = (usize, usize, &'a T)>
    where
        T: 'a,
    {
        self.rows()
            .enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, v)| (r, c, v)))
    }

    /// `(r, c)` of every cell matching `pred`, in row-major order.
    pub fn positions<'a>(
        &'a self,
        mut pred: impl FnMut(&T) -> bool + 'a,
    ) -> impl Iterator<Item = (usize, usize)>
    where
        T: 'a,
    {
        self.cells()
            .filter_map(move |(r, c, v)| pred(v).then_some((r, c)))
    }

    /// `(r, c)` of the first cell equal to `value`.
    pub fn find(&self, value: &T) -> Option<(usize, usize)>
    where
        T: PartialEq,
    {
        self.positions(|v| v == value).next()
    }

    /// In-bounds orthogonal neighbors of `(r, c)`.
    pub fn neighbors4(
        &self,
        r: usize,
        c: usize,
    ) -> impl Iterator<Item = (usize, usize)> + use<T, S> {
        crate::common::utils::neighbors(r, c, self.height, self.width)
    }

    /// In-bounds orthogonal and diagonal neighbors of `(r, c)`.
    pub fn neighbors8(
        &self,
        r: usize,
        c: usize,
    ) -> impl Iterator<Item = (usize, usize)> + use<T, S> {
        crate::common::utils::neighbors_diag(r, c, self.height, self.width)
    }

    /// A compact grid of `f` applied to every cell.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<Vec<U>> {
        Grid {
            data: self.rows().flatten().map(f).collect(),
            width: self.width,
            height: self.height,
            stride: self.width,
        }
    }

    /// A compact grid whose rows are this grid's columns.
    pub fn transposed(&self) -> Grid<Vec<T>>
    where
        T: Clone,
    {
        Grid {
            data: self.cols().flatten().cloned().collect(),
            width: self.height,
            height: self.width,
            stride: self.height,
        }
    }

    /// An owned copy with the same layout, for mutating a borrowed grid.
    pub fn to_vec(&self) -> Grid<Vec<T>>
    where
        T: Clone,
    {
        Grid {
            data: self.data.to_vec(),
            width: self.width,
            height: self.height,
            stride: self.stride,
        }
    }
}

impl<T, S: DerefMut<Target = [T]>> Grid<S> {
    pub fn get_mut(&mut self, r: usize, c: usize) -> Option<&mut T> {
        if self.contains(r, c) {
            let idx = self.idx(r, c);
            self.data.get_mut(idx)
        } else {
            None
        }
    }

    pub fn row_mut(&mut self, r: usize) -> &mut [T] {
        assert!(r < self.height, "row {r} out of bounds");
        let start = r * self.stride;
        &mut self.data[start..start + self.width]
    }

    /// Column `c`, top to bottom.
    pub fn col_mut<'a>(
        &'a mut self,
        c: usize,
    ) -> impl DoubleEndedIterator<Item = &'a mut T> + ExactSizeIterator
    where
        T: 'a,
    {
        assert!(c < self.width, "column {c} out of bounds");
        self.data
            .get_mut(c..)
            .unwrap_or_default()
            .iter_mut()
            .step_by(self.stride)
    }
}

impl<T, S: Deref<Target = [T]>> Index<(usize, usize)> for Grid<S> {
    type Output = T;

    fn index(&self, (r, c): (usize, usize)) -> &T {
        debug_assert!(self.contains(r, c), "({r}, {c}) out of bounds");
        &self.data[self.idx(r, c)]
    }
}

impl<T, S: DerefMut<Target = [T]>> IndexMut<(usize, usize)> for Grid<S> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        debug_assert!(self.contains(r, c), "({r}, {c}) out of bounds");
        let idx = self.idx(r, c);
        &mut self.data[idx]
    }
}

impl<S: Deref<Target = [u8]>> fmt::Display for Grid<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            writeln!(f, "{}", row.escape_ascii())?;
        }
        Ok(())
    }
}

#[cfg(feature = "common_test")]
#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = b"abc\ndef";

    #[test]
    fn from_bytes_with_and_without_trailing_newline() {
        for input in [SAMPLE, b"abc\ndef\n"] {
            let grid = Grid::from_bytes(input);
            assert_eq!((grid.width(), grid.height(), grid.stride()), (3, 2, 4));
            assert_eq!(grid.rows().collect::<Vec<_>>(), [b"abc", b"def"]);
            assert_eq!(grid.to_string(), "abc\ndef\n");
        }

        let empty = Grid::from_bytes(b"");
        assert_eq!((empty.width(), empty.height()), (0, 0));
        assert_eq!(empty.rows().count(), 0);
    }

    #[test]
    #[should_panic(expected = "rows must all be 3 bytes wide")]
    fn from_bytes_rejects_ragged_rows() {
        Grid::from_bytes(b"abc\nde");
    }

    #[test]
    fn get_stays_inside_width_and_height() {
        let grid = Grid::from_bytes(SAMPLE);
        assert_eq!(grid.get(1, 2), Some(&b'f'));
        assert_eq!(grid.get(0, 3), None, "the newline is not a cell");
        assert_eq!(grid.get(2, 0), None);
        assert_eq!(grid.get_signed(-1, 0), None);
        assert_eq!(grid.get_signed(0, -1), None);
        assert_eq!(grid.get_signed(1, 0), Some(&b'd'));
        assert_eq!(grid[(0, 1)], b'b');
    }

    #[test]
    fn columns_have_height_cells_and_reverse() {
        for input in [SAMPLE, b"abc\ndef\n"] {
            let grid = Grid::from_bytes(input);
            let cols: Vec<Vec<u8>> = grid.cols().map(|col| col.copied().collect()).collect();
            assert_eq!(cols, [b"ad", b"be", b"cf"]);
            assert_eq!(grid.col(2).len(), 2);
            assert_eq!(grid.col(0).rev().copied().collect::<Vec<_>>(), b"da");
        }
    }

    #[test]
    fn positions_skip_the_gap_column() {
        let grid = Grid::from_bytes(b"#.#\n.#.\n");
        assert_eq!(
            grid.positions(|&b| b == b'#').collect::<Vec<_>>(),
            [(0, 0), (0, 2), (1, 1)]
        );
        assert_eq!(grid.find(&b'.'), Some((0, 1)));
        assert_eq!(grid.positions(|&b| b == b'\n').count(), 0);
    }

    #[test]
    fn map_and_transpose_are_compact() {
        let grid = Grid::from_bytes(SAMPLE);

        let upper = grid.map(u8::to_ascii_uppercase);
        assert_eq!(upper.stride(), 3);
        assert_eq!(upper.to_string(), "ABC\nDEF\n");

        let transposed = grid.transposed();
        assert_eq!((transposed.width(), transposed.height()), (2, 3));
        assert_eq!(transposed.to_string(), "ad\nbe\ncf\n");
        assert_eq!(transposed.transposed().to_string(), grid.to_string());
    }

    #[test]
    fn mutation_through_owned_grids() {
        let mut grid = Grid::from_bytes(SAMPLE).to_vec();
        grid[(0, 0)] = b'x';
        *grid.get_mut(1, 1).unwrap() = b'y';
        grid.col_mut(2).for_each(|b| *b = b'z');
        grid.row_mut(1)[0] = b'w';
        assert_eq!(grid.to_string(), "xbz\nwyz\n");
        assert_eq!(grid.get_mut(0, 3), None);

        let mut blank = Grid::new(2, 2, b'.');
        blank[(1, 0)] = b'#';
        assert_eq!(blank.to_string(), "..\n#.\n");
        assert_eq!(blank.col(0).copied().collect::<Vec<_>>(), b".#");
    }

    #[test]
    fn neighbors_stay_in_bounds() {
        let grid = Grid::from_bytes(SAMPLE);
        assert_eq!(grid.neighbors4(0, 0).collect::<Vec<_>>(), [(0, 1), (1, 0)]);
        assert_eq!(grid.neighbors8(0, 2).count(), 3);
    }
}
