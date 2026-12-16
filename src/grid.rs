use crate::{
    dijkstra::{Dijkstrable, PqElement},
    dir::{Dir4, Direction},
    point::Point2d,
};

use std::{fmt, iter, ops};

/// Wrapper around a `Vec<Vec<T>>` that implements a few helper functions, and satisfies traits
/// `Display` and `From<&Vec<&str>>`, which is generally useful for Advent problems.
#[derive(Clone, Debug, Eq, PartialEq, derive_more::Deref, derive_more::DerefMut)]
pub struct Grid<T>(pub Vec<Vec<T>>);

#[allow(dead_code)]
impl<T> Grid<T> {
    /// The width of the grid.
    pub fn width(&self) -> usize {
        if self.is_empty() { 0 } else { self[0].len() }
    }

    /// The height of the grid.
    pub fn height(&self) -> usize {
        self.len()
    }

    /// Gets the item at `(x, y)`.
    pub fn at(&self, x: usize, y: usize) -> &T {
        &self[y][x]
    }

    /// Gets the item at `p`.
    pub fn at_point(&self, p: &Point2d<usize>) -> &T {
        self.at(p.x(), p.y())
    }

    /// Gets the item at `u`.
    pub fn at_usizes(&self, u: (usize, usize)) -> &T {
        self.at(u.0, u.1)
    }

    /// Gets the mutable item at `(x, y)`.
    pub fn at_mut(&mut self, x: usize, y: usize) -> &mut T {
        &mut self[y][x]
    }

    /// Gets the mutable item at `p`.
    pub fn at_point_mut(&mut self, p: &Point2d<usize>) -> &mut T {
        self.at_mut(p.x(), p.y())
    }

    /// Gets the mutable item at `u`.
    pub fn at_usizes_mut(&mut self, u: (usize, usize)) -> &mut T {
        self.at_mut(u.0, u.1)
    }

    /// Iterates through each item in the grid left-to-right, top-to-bottom, and runs the provided
    /// function. The function takes in the `x` and `y` coordinates of the item, plus the item
    /// itself.
    pub fn for_each<F>(&self, f: &mut F)
    where
        Self: Sized,
        F: FnMut(usize, usize, &T),
    {
        self.iter()
            .enumerate()
            .for_each(|(y, row)| row.iter().enumerate().for_each(|(x, tile)| f(x, y, tile)));
    }

    /// Iterates through each mutable item in the grid left-to-right, top-to-bottom, and runs the
    /// provided function. The function takes in the `x` and `y` coordinates of the item, plus the
    /// item itself.
    pub fn for_each_mut<F>(&mut self, f: &mut F)
    where
        Self: Sized,
        F: FnMut(usize, usize, &mut T),
    {
        self.iter_mut().enumerate().for_each(|(y, row)| {
            row.iter_mut()
                .enumerate()
                .for_each(|(x, tile)| f(x, y, tile))
        });
    }

    /// Like `Iterator::Map()`, but for 2 dimensions. Iterates  left-to-right, top-to-bottom. The
    /// function takes in the `x` and `y` coordinates of the item, plus the item itself.
    pub fn map<B, F>(&self, f: &mut F) -> Vec<Vec<B>>
    where
        Self: Sized,
        F: FnMut(usize, usize, &T) -> B,
    {
        self.iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, tile)| f(x, y, tile))
                    .collect()
            })
            .collect()
    }
}

impl<T> fmt::Display for Grid<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            for tile in row {
                write!(f, "{}", tile)?;
            }
        }
        Ok(())
    }
}

impl<T> From<&Vec<&str>> for Grid<T>
where
    T: From<char>,
{
    fn from(v: &Vec<&str>) -> Self {
        Self(
            v.iter()
                .map(|row| row.chars().map(T::from).collect())
                .collect(),
        )
    }
}

/// An `(item, dist)` pair for use in `DijkstrableGrid`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DijkstrableItem<T, I>
where
    I: Ord + Copy + ops::Add<Output = I>,
{
    pub item: T,
    pub dist: Option<I>,
}

impl<T, I> fmt::Display for DijkstrableItem<T, I>
where
    T: fmt::Display,
    I: Ord + Copy + ops::Add<Output = I>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.item.fmt(f)
    }
}

impl<T, I> From<char> for DijkstrableItem<T, I>
where
    T: From<char>,
    I: Ord + Copy + ops::Add<Output = I>,
{
    fn from(c: char) -> Self {
        Self {
            item: T::from(c),
            dist: None,
        }
    }
}

/// Like `Grid`, but it implements the `Dijkstrable` trait. Items are `DijkstrableItem`s instead of
/// just raw items, so it's less convenient to use if you don't specifically need to run
/// `dijkstra()`. Very limited customizability, but tends to work for most relevant Advent
/// problems.
#[derive(Clone, Debug, Eq, PartialEq, derive_more::Deref, derive_more::DerefMut)]
pub struct DijkstrableGrid<T, I>
where
    T: PartialEq,
    I: Ord + Copy + ops::Add<Output = I> + num_traits::One,
{
    #[deref]
    #[deref_mut]
    pub grid: Grid<DijkstrableItem<T, I>>,
    pub impossibles: Option<Vec<T>>,
}

impl<T, I> DijkstrableGrid<T, I>
where
    T: PartialEq,
    I: Ord + Copy + ops::Add<Output = I> + num_traits::One,
{
    /// Sets the set of 'impossible' elements. Needs to be called before `dijkstra()`.
    pub fn set_impossibles(&mut self, impossibles: Vec<T>) {
        self.impossibles = Some(impossibles);
    }

    /// Resets the distances in `DijkstrableItem`. Should be called between invocations of
    /// `dijkstra()`.
    pub fn reset(&mut self) {
        self.for_each_mut(&mut |_, _, item| item.dist = None);
    }
}

impl<T, I> Dijkstrable for DijkstrableGrid<T, I>
where
    T: PartialEq,
    I: Ord + Copy + ops::Add<Output = I> + num_traits::One,
{
    type Point = (usize, usize);
    type Bounds = (usize, usize);
    type Dist = I;
    type PQE = PqElement<(usize, usize), I>;

    fn neighbours(
        &self,
        p: Self::Point,
        b: Self::Bounds,
    ) -> impl Iterator<Item = (Self::Point, Self::Dist)> {
        iter::zip(Dir4::iter_valid_usizes_deltas(p, b), iter::repeat(I::one()))
    }

    fn is_impossible(&self, p: Self::Point) -> bool {
        self.impossibles
            .as_ref()
            .expect("set_impossibles() must be called before is_impossible()")
            .contains(&self.at_usizes(p).item)
    }

    fn dist(&self, p: Self::Point) -> Option<Self::Dist> {
        self.at_usizes(p).dist
    }

    fn set_dist(&mut self, p: Self::Point, dist: Option<Self::Dist>) {
        self.at_usizes_mut(p).dist = dist;
    }
}

impl<T, I> fmt::Display for DijkstrableGrid<T, I>
where
    T: PartialEq + fmt::Display,
    I: Ord + Copy + ops::Add<Output = I> + num_traits::One,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.grid.fmt(f)
    }
}

impl<T, I> From<&Vec<&str>> for DijkstrableGrid<T, I>
where
    T: PartialEq + From<char>,
    I: Ord + Copy + ops::Add<Output = I> + num_traits::One,
{
    fn from(v: &Vec<&str>) -> Self {
        Self {
            grid: Grid::from(v),
            impossibles: None,
        }
    }
}
