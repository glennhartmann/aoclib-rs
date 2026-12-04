use crate::{option_min_max::OptionMinMax, point::Point2d};

/// Builds a sparse vector representing the 2D grid in `v`. The predicate `pred` indicates is used
/// to determine if a value should be included in the sparse vector (`true`).
///
/// ```
/// use aoclib_rs::{point::Point2d, vec::build_sparse_2d_grid};
///
/// let v = vec![vec![1, 2, 0], vec![0, 3, 0], vec![3, 4, 5]];
/// let s = build_sparse_2d_grid(&v, |_, v| *v != 0);
/// assert_eq!(
///     s,
///     vec![
///         (Point2d::new(0, 0), 1),
///         (Point2d::new(1, 0), 2),
///         (Point2d::new(1, 1), 3),
///         (Point2d::new(0, 2), 3),
///         (Point2d::new(1, 2), 4),
///         (Point2d::new(2, 2), 5),
///     ]
/// );
/// ```
pub fn build_sparse_2d_grid<V, P>(v: &[Vec<V>], mut pred: P) -> Vec<(Point2d<usize>, V)>
where
    V: Clone,
    P: FnMut(&Point2d<usize>, &V) -> bool,
{
    let mut s = Vec::new();

    v.iter().enumerate().for_each(|(y, row)| {
        row.iter().enumerate().for_each(|(x, cell)| {
            let p = Point2d::new(x, y);
            let c = cell.clone();
            if pred(&p, &c) {
                s.push((p, c));
            }
        })
    });

    s
}

/// Converts a sparse 2D grid `s` into a non-sparse `Vec<Vec<V>>` grid, using `empty` wherever `s`
/// doesn't have a value.
/// ```
/// use aoclib_rs::vec::{build_sparse_2d_grid, explode_sparse_2d_grid};
///
/// let v = vec![vec![1, 2, 0], vec![0, 3, 0], vec![3, 4, 5]];
/// let s = build_sparse_2d_grid(&v, |_, v| *v != 0);
/// let v2 = explode_sparse_2d_grid(&s, 0);
/// assert_eq!(v, v2);
/// ```
pub fn explode_sparse_2d_grid<V: Clone>(s: &[(Point2d<usize>, V)], empty: V) -> Vec<Vec<V>> {
    if s.is_empty() {
        return Vec::new();
    }

    let (mut x, mut y) = (OptionMinMax::NONE, OptionMinMax::NONE);
    s.iter().for_each(|(p, _)| {
        x = x.max(p.x());
        y = y.max(p.y());
    });

    explode_sparse_2d_grid_to_dimens(s, empty, x.unwrap() + 1, y.unwrap() + 1)
}

/// Like `explode_sparse_2d_grid()`, but takes in a static size for the resulting `Vec<Vec<V>>`.
/// Prefer using `explode_sparse_2d_grid()` unless you know for sure that `width` and `height` are
/// large enough.
pub fn explode_sparse_2d_grid_to_dimens<V: Clone>(
    s: &[(Point2d<usize>, V)],
    empty: V,
    width: usize,
    height: usize,
) -> Vec<Vec<V>> {
    let mut v = vec![vec![empty; width]; height];
    s.iter().for_each(|(p, val)| v[p.y()][p.x()] = val.clone());
    v
}
