pub mod histogram;

use crate::{option_min_max::OptionMinMax, point::Point2d};

use std::{collections::HashMap, hash::Hash};

/// Converts a `HashMap<K, V>` into a `Vec<(K, V)>` sorted by `K`.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::sort_by_key;
///
/// let m = HashMap::from([(8, 2), (2, 4), (5, 1), (9, 3)]);
/// assert_eq!(sort_by_key(m), vec![(2, 4), (5, 1), (8, 2), (9, 3)]);
/// ```
pub fn sort_by_key<K, V>(m: HashMap<K, V>) -> Vec<(K, V)>
where
    K: Clone + Ord,
{
    let mut v: Vec<(K, V)> = m.into_iter().collect();
    v.sort_by_key(|a| a.0.clone());
    v
}

/// Converts a `HashMap<K, V>` into a `Vec<(K, V)>` sorted by `V`.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::sort_by_val;
///
/// let m = HashMap::from([(1, 2), (3, 4), (8, 1), (9, 3)]);
/// assert_eq!(sort_by_val(m), vec![(8, 1), (1, 2), (9, 3), (3, 4)]);
/// ```
pub fn sort_by_val<K, V>(m: HashMap<K, V>) -> Vec<(K, V)>
where
    V: Clone + Ord,
{
    let mut v: Vec<(K, V)> = m.into_iter().collect();
    v.sort_by_key(|a| a.1.clone());
    v
}

/// Checks predicate `before(k, v)` for passed-in `k` and corresponding `v` from `m`. If `true`,
/// removes `(k, v)` from `m` and returns. Otherwise, computes a new `v` according to
/// `modify(k, v)` and checks that against the predicate `after(k, v)`. If `true`, removes `(k, v)`
/// from `m` and returns. Otherwise reinserts the new `v` back into `m`.
///
/// Returns error if `k` was not in `m` to begin with.
///
/// For a practical use-case, see `aoclib_rs::hash_map::histogram::decrement_and_remove_at_0()`.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::modify_and_maybe_remove;
///
/// let mut m = HashMap::from([(1, 2), (3, 4), (5, 6)]);
///
/// // doesn't trigger either predicate
/// modify_and_maybe_remove(&mut m, &1, |_, v| *v == 0, |_, v| *v - 2, |_, v| *v == 50).unwrap();
/// assert_eq!(m, HashMap::from([(1, 0), (3, 4), (5, 6)]));
///
/// // triggers the `before()` predicate and gets removed prior to modification
/// modify_and_maybe_remove(&mut m, &1, |_, v| *v == 0, |_, v| *v - 2, |_, v| *v == 50).unwrap();
/// assert_eq!(m, HashMap::from([(3, 4), (5, 6)]));
///
/// // doesn't trigger either predicate
/// modify_and_maybe_remove(&mut m, &3, |_, v| *v == 50, |_, v| *v - 2, |_, v| *v == 0).unwrap();
/// assert_eq!(m, HashMap::from([(3, 2), (5, 6)]));
///
/// // triggers the `after()` predicate and gets removed after modification
/// modify_and_maybe_remove(&mut m, &3, |_, v| *v == 50, |_, v| *v - 2, |_, v| *v == 0).unwrap();
/// assert_eq!(m, HashMap::from([(5, 6)]));
///
/// // key not in map
/// assert!(
///     modify_and_maybe_remove(&mut m, &3, |_, v| *v == 50, |_, v| *v - 2, |_, v| *v == 0)
///         .is_err()
/// );
/// ```
pub fn modify_and_maybe_remove<K, V, FB, FM, FA>(
    m: &mut HashMap<K, V>,
    k: &K,
    before: FB,
    modify: FM,
    after: FA,
) -> anyhow::Result<()>
where
    K: Clone + Eq + Hash,
    V: Clone,
    FB: FnOnce(&K, &V) -> bool,
    FM: FnOnce(&K, &V) -> V,
    FA: FnOnce(&K, &V) -> bool,
{
    let v = m.get(k).ok_or(anyhow::anyhow!("key not found"))?;
    if before(k, v) {
        m.remove(k);
        return Ok(());
    }

    let v = modify(k, v);
    if after(k, &v) {
        m.remove(k);
        return Ok(());
    }

    m.insert(k.clone(), v.clone());
    Ok(())
}

/// Like `modify_and_maybe_remove()`, but without the `after()` predicate.
pub fn modify_and_maybe_remove_before<K, V, FB, FM>(
    m: &mut HashMap<K, V>,
    k: &K,
    before: FB,
    modify: FM,
) -> anyhow::Result<()>
where
    K: Clone + Eq + Hash,
    V: Clone,
    FB: FnOnce(&K, &V) -> bool,
    FM: FnOnce(&K, &V) -> V,
{
    modify_and_maybe_remove(m, k, before, modify, |_, _| false)
}

/// Like `modify_and_maybe_remove()`, but without the `before()` predicate.
pub fn modify_and_maybe_remove_after<K, V, FM, FA>(
    m: &mut HashMap<K, V>,
    k: &K,
    modify: FM,
    after: FA,
) -> anyhow::Result<()>
where
    K: Clone + Eq + Hash,
    V: Clone,
    FM: FnOnce(&K, &V) -> V,
    FA: FnOnce(&K, &V) -> bool,
{
    modify_and_maybe_remove(m, k, |_, _| false, modify, after)
}

/// Builds a sparse map representing the 2D grid in `v`. The predicate `pred` indicates is used to
/// determine if a value should be included in the map (`true`).
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::{hash_map::build_sparse_2d_grid, point::Point2d};
///
/// let v = vec![vec![1, 2, 0], vec![0, 3, 0], vec![3, 4, 5]];
/// let s = build_sparse_2d_grid(&v, |_, v| *v != 0);
/// assert_eq!(
///     s,
///     HashMap::from([
///         (Point2d::new(0, 0), 1),
///         (Point2d::new(1, 0), 2),
///         (Point2d::new(1, 1), 3),
///         (Point2d::new(0, 2), 3),
///         (Point2d::new(1, 2), 4),
///         (Point2d::new(2, 2), 5),
///     ])
/// );
/// ```
pub fn build_sparse_2d_grid<V, P>(v: &[Vec<V>], mut pred: P) -> HashMap<Point2d<usize>, V>
where
    V: Clone,
    P: FnMut(&Point2d<usize>, &V) -> bool,
{
    let mut m = HashMap::new();

    v.iter().enumerate().for_each(|(y, row)| {
        row.iter().enumerate().for_each(|(x, cell)| {
            let p = Point2d::new(x, y);
            let c = cell.clone();
            if pred(&p, &c) {
                m.insert(p, c);
            }
        })
    });

    m
}

/// Converts a sparse 2D grid `m` into a non-sparse `Vec<Vec<V>>` grid, using `empty` wherever `m`
/// doesn't have a value.
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::{build_sparse_2d_grid, explode_sparse_2d_grid};
///
/// let v = vec![vec![1, 2, 0], vec![0, 3, 0], vec![3, 4, 5]];
/// let s = build_sparse_2d_grid(&v, |_, v| *v != 0);
/// let v2 = explode_sparse_2d_grid(&s, 0);
/// assert_eq!(v, v2);
/// ```
pub fn explode_sparse_2d_grid<V: Clone>(m: &HashMap<Point2d<usize>, V>, empty: V) -> Vec<Vec<V>> {
    if m.is_empty() {
        return Vec::new();
    }

    let (mut x, mut y) = (OptionMinMax::NONE, OptionMinMax::NONE);
    m.iter().for_each(|(p, _)| {
        x = x.max(p.x());
        y = y.max(p.y());
    });

    explode_sparse_2d_grid_to_dimens(m, empty, x.unwrap() + 1, y.unwrap() + 1)
}

/// Like `explode_sparse_2d_grid()`, but takes in a static size for the resulting `Vec<Vec<V>>`.
/// Prefer using `explode_sparse_2d_grid()` unless you know for sure that `width` and `height` are
/// large enough.
pub fn explode_sparse_2d_grid_to_dimens<V: Clone>(
    m: &HashMap<Point2d<usize>, V>,
    empty: V,
    width: usize,
    height: usize,
) -> Vec<Vec<V>> {
    let mut v = vec![vec![empty; width]; height];
    m.iter().for_each(|(p, val)| v[p.y()][p.x()] = val.clone());
    v
}
