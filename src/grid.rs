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

impl<T> Grid<T> {
    /// The width of the grid.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// assert_eq!(grid.width(), 3);
    /// ```
    pub fn width(&self) -> usize {
        if self.is_empty() { 0 } else { self[0].len() }
    }

    /// The height of the grid.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// assert_eq!(grid.height(), 3);
    /// ```
    pub fn height(&self) -> usize {
        self.len()
    }

    /// Gets the item at `(x, y)`.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// assert_eq!(*grid.at(1, 0), 2);
    /// ```
    pub fn at(&self, x: usize, y: usize) -> &T {
        &self[y][x]
    }

    /// Gets the item at `p`.
    ///
    /// ```
    /// use aoclib_rs::{grid::Grid, point::Point2d};
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// assert_eq!(*grid.at_point(&Point2d::new(1, 0)), 2);
    /// ```
    pub fn at_point(&self, p: &Point2d<usize>) -> &T {
        self.at(p.x(), p.y())
    }

    /// Gets the item at `u`.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// assert_eq!(*grid.at_usizes((1, 0)), 2);
    /// ```
    pub fn at_usizes(&self, u: (usize, usize)) -> &T {
        self.at(u.0, u.1)
    }

    /// Gets the mutable item at `(x, y)`.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    ///
    /// let mut grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// *grid.at_mut(1, 0) = 5;
    /// assert_eq!(
    ///     grid,
    ///     Grid(vec![vec![1, 5, 3], vec![4, 5, 6], vec![7, 8, 9]])
    /// );
    /// ```
    pub fn at_mut(&mut self, x: usize, y: usize) -> &mut T {
        &mut self[y][x]
    }

    /// Gets the mutable item at `p`.
    ///
    /// ```
    /// use aoclib_rs::{grid::Grid, point::Point2d};
    ///
    /// let mut grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// *grid.at_point_mut(&Point2d::new(1, 0)) = 5;
    /// assert_eq!(
    ///     grid,
    ///     Grid(vec![vec![1, 5, 3], vec![4, 5, 6], vec![7, 8, 9]])
    /// );
    /// ```
    pub fn at_point_mut(&mut self, p: &Point2d<usize>) -> &mut T {
        self.at_mut(p.x(), p.y())
    }

    /// Gets the mutable item at `u`.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    ///
    /// let mut grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// *grid.at_usizes_mut((1, 0)) = 5;
    /// assert_eq!(
    ///     grid,
    ///     Grid(vec![vec![1, 5, 3], vec![4, 5, 6], vec![7, 8, 9]])
    /// );
    /// ```
    pub fn at_usizes_mut(&mut self, u: (usize, usize)) -> &mut T {
        self.at_mut(u.0, u.1)
    }

    /// Iterates through each item in the grid left-to-right, top-to-bottom, and runs the provided
    /// function. The function takes in the `x` and `y` coordinates of the item, plus the item
    /// itself.
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    ///
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// let mut grid2 = Grid(vec![vec![0; 3]; 3]);
    /// grid.for_each(&mut |x, y, cell| *grid2.at_mut(x, y) = *cell);
    /// assert_eq!(grid2, grid);
    /// ```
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
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    ///
    /// let mut grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// grid.for_each_mut(&mut |_, _, cell| *cell += 2);
    /// assert_eq!(
    ///     grid,
    ///     Grid(vec![vec![3, 4, 5], vec![6, 7, 8], vec![9, 10, 11]])
    /// );
    /// ```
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
    ///
    /// ```
    /// use aoclib_rs::grid::Grid;
    ///
    /// let grid = Grid(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
    /// let grid2 = grid.map(&mut |_, _, cell| *cell + 2);
    /// assert_eq!(
    ///     grid2,
    ///     Grid(vec![vec![3, 4, 5], vec![6, 7, 8], vec![9, 10, 11]])
    /// );
    /// ```
    pub fn map<B, F>(&self, f: &mut F) -> Grid<B>
    where
        Self: Sized,
        F: FnMut(usize, usize, &T) -> B,
    {
        Grid(
            self.iter()
                .enumerate()
                .map(|(y, row)| {
                    row.iter()
                        .enumerate()
                        .map(|(x, tile)| f(x, y, tile))
                        .collect()
                })
                .collect(),
        )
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

#[cfg(test)]
mod grid_tests {
    use super::*;

    use char_enum_derive::CharEnum;

    #[derive(Debug, PartialEq, CharEnum)]
    enum Tile {
        #[char('.')]
        Empty,

        #[char('#')]
        Wall,

        #[char('@')]
        Player,

        #[char('%')]
        Enemy,

        #[char('$')]
        Goal,
    }

    #[test]
    fn test_grid_from_vec_str() {
        let v = vec![
            "#######", "#...@.#", "#...#.#", "#%.#..#", "#.#..##", "#....$#", "#######",
        ];
        assert_eq!(
            Grid::from(&v),
            Grid(vec![
                vec![
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall
                ],
                vec![
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Player,
                    Tile::Empty,
                    Tile::Wall
                ],
                vec![
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Wall
                ],
                vec![
                    Tile::Wall,
                    Tile::Enemy,
                    Tile::Empty,
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Wall
                ],
                vec![
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Wall,
                    Tile::Wall
                ],
                vec![
                    Tile::Wall,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Empty,
                    Tile::Goal,
                    Tile::Wall
                ],
                vec![
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall,
                    Tile::Wall
                ]
            ])
        );
    }

    #[test]
    fn test_grid_display() {
        let v = vec![
            "#######", "#...@.#", "#...#.#", "#%.#..#", "#.#..##", "#....$#", "#######",
        ];
        let g: Grid<Tile> = Grid::from(&v);
        assert_eq!(g.to_string(), v.join("\n"));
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

#[cfg(test)]
mod dijkstrable_item_tests {
    use super::*;

    use char_enum_derive::CharEnum;

    #[derive(Debug, PartialEq, CharEnum)]
    enum Tile {
        #[char('.')]
        Empty,
    }

    #[test]
    fn test_dijkstrable_item_from_char() {
        assert_eq!(
            DijkstrableItem::from('.'),
            DijkstrableItem {
                item: Tile::Empty,
                dist: None::<i64>,
            }
        );
    }

    #[test]
    fn test_dijkstrable_item_display() {
        let di: DijkstrableItem<Tile, i64> = DijkstrableItem::from('.');
        assert_eq!(di.to_string(), ".");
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
    ///
    /// ```
    /// use aoclib_rs::grid::{DijkstrableGrid, DijkstrableItem, Grid};
    ///
    /// let mut dg: DijkstrableGrid<i64, i64> = DijkstrableGrid {
    ///     grid: Grid({
    ///         vec![vec![
    ///             DijkstrableItem {
    ///                 item: 1,
    ///                 dist: Some(1),
    ///             },
    ///             DijkstrableItem {
    ///                 item: 2,
    ///                 dist: Some(2),
    ///             },
    ///             DijkstrableItem {
    ///                 item: 3,
    ///                 dist: Some(3),
    ///             },
    ///         ]]
    ///     }),
    ///     impossibles: Some(vec![3]),
    /// };
    /// dg.reset();
    ///
    /// assert_eq!(
    ///     dg,
    ///     DijkstrableGrid {
    ///         grid: Grid({
    ///             vec![vec![
    ///                 DijkstrableItem {
    ///                     item: 1,
    ///                     dist: None,
    ///                 },
    ///                 DijkstrableItem {
    ///                     item: 2,
    ///                     dist: None,
    ///                 },
    ///                 DijkstrableItem {
    ///                     item: 3,
    ///                     dist: None,
    ///                 },
    ///             ]]
    ///         }),
    ///         impossibles: Some(vec![3]),
    ///     }
    /// );
    /// ```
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

#[cfg(test)]
mod dijkstrable_grid_tests {
    use super::*;

    use char_enum_derive::CharEnum;

    #[derive(Debug, PartialEq, CharEnum)]
    enum Tile {
        #[char('.')]
        Empty,

        #[char('#')]
        Wall,

        #[char('@')]
        Player,

        #[char('%')]
        Enemy,

        #[char('$')]
        Goal,
    }

    #[test]
    fn test_dijkstrable_grid_from_vec_str() {
        let v = vec!["#######", "#...@.#"];
        let mut dg = DijkstrableGrid::from(&v);
        dg.set_impossibles(vec![Tile::Wall]);

        assert_eq!(
            dg,
            DijkstrableGrid {
                grid: Grid(vec![
                    vec![
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                    ],
                    vec![
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Empty,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Empty,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Empty,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Player,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Empty,
                            dist: None::<i64>,
                        },
                        DijkstrableItem {
                            item: Tile::Wall,
                            dist: None::<i64>,
                        },
                    ],
                ]),
                impossibles: Some(vec![Tile::Wall]),
            }
        );
    }

    #[test]
    fn test_dijkstrable_grid_display() {
        let v = vec![
            "#######", "#...@.#", "#...#.#", "#%.#..#", "#.#..##", "#....$#", "#######",
        ];
        let dg: DijkstrableGrid<Tile, i64> = DijkstrableGrid::from(&v);
        assert_eq!(dg.to_string(), v.join("\n"));
    }

    #[test]
    fn test_dijkstrable_grid_dijkstra() {
        let v = vec![
            "#######", "#...@.#", "#...#.#", "#%.#..#", "#.#..##", "#....$#", "#######",
        ];
        let mut dg: DijkstrableGrid<Tile, i64> = DijkstrableGrid::from(&v);
        dg.set_impossibles(vec![Tile::Wall]);
        dg.dijkstra((4, 1), 0, (dg.width(), dg.height()));

        let dg_dists = dg.map(&mut |_, _, item| item.dist);

        assert_eq!(
            dg_dists,
            Grid(vec![
                vec![None, None, None, None, None, None, None],
                vec![None, Some(3), Some(2), Some(1), Some(0), Some(1), None],
                vec![None, Some(4), Some(3), Some(2), None, Some(2), None],
                vec![None, Some(5), Some(4), None, Some(4), Some(3), None],
                vec![None, Some(6), None, Some(6), Some(5), None, None],
                vec![None, Some(7), Some(8), Some(7), Some(6), Some(7), None],
                vec![None, None, None, None, None, None, None],
            ]),
        );
    }
}
