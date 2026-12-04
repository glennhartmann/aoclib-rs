use crate::hash_map::sort_by_val;

use std::{collections::HashMap, hash::Hash, ops};

use num_traits::One;

/// Creates a histogram of occurrences of `I::Item`s in `it`, represented as a
/// `HashMap<I::Item, N>`, where `N` is any numeric type that can be `ops::AddAssign`ed.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::histogram;
///
/// let v = vec![1, 2, 3, 1, 1, 2, 4, 5, 4, 5, 4, 5, 6, 6];
/// let h: HashMap<i64, i64> = histogram(v.into_iter());
/// assert_eq!(
///     h,
///     HashMap::from([(1, 3), (2, 2), (3, 1), (4, 3), (5, 3), (6, 2)])
/// );
/// ```
pub fn histogram<I, N>(it: I) -> HashMap<I::Item, N>
where
    I: Iterator,
    I::Item: Eq + Hash,
    N: ops::AddAssign<N> + One,
{
    let mut hm: HashMap<I::Item, N> = HashMap::new();
    it.for_each(|n| {
        hm.entry(n)
            .and_modify(|e| *e += N::one())
            .or_insert(N::one());
    });
    hm
}

/// Creates a histogram of occurrences of `I::Item`s in `it`, represented as a
/// `Vec<(I::Item, N)>`, where `N` is any cloneable numeric type that can be `ops::AddAssign`ed.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::sorted_histogram;
///
/// let v = vec![
///     1, 2, 3, 1, 5, 1, 2, 4, 5, 1, 4, 5, 4, 1, 5, 6, 5, 6, 4, 6, 5,
/// ];
/// let h: Vec<(i64, i64)> = sorted_histogram(v.into_iter());
/// assert_eq!(h, vec![(3, 1), (2, 2), (6, 3), (4, 4), (1, 5), (5, 6)]);
/// ```
pub fn sorted_histogram<I, N>(it: I) -> Vec<(I::Item, N)>
where
    I: Iterator,
    I::Item: Eq + Hash,
    N: ops::AddAssign<N> + Clone + One + Ord,
{
    sort_by_val(histogram(it))
}
