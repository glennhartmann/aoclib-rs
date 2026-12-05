use crate::hash_map::{modify_and_maybe_remove_after, sort_by_key, sort_by_val};

use std::{collections::HashMap, hash::Hash, ops};

use num_traits::{One, Zero};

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
    it.for_each(|n| increment_from_0(&mut hm, n));
    hm
}

/// Creates a histogram of occurrences of `I::Item`s in `it`, represented as a `Vec<(I::Item, N)>`,
/// sorted by key, where `N` is any cloneable numeric type that can be `ops::AddAssign`ed.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::histogram_sorted_by_key;
///
/// let v = vec![
///     1, 2, 3, 1, 5, 1, 2, 4, 5, 1, 4, 5, 4, 1, 5, 6, 5, 6, 4, 6, 5,
/// ];
/// let h: Vec<(i64, i64)> = histogram_sorted_by_key(v.into_iter());
/// assert_eq!(h, vec![(1, 5), (2, 2), (3, 1), (4, 4), (5, 6), (6, 3)]);
/// ```
pub fn histogram_sorted_by_key<I, N>(it: I) -> Vec<(I::Item, N)>
where
    I: Iterator,
    I::Item: Clone + Eq + Hash + Ord,
    N: ops::AddAssign<N> + One,
{
    sort_by_key(histogram(it))
}

/// Creates a histogram of occurrences of `I::Item`s in `it`, represented as a `Vec<(I::Item, N)>`,
/// sorted by occurrence count, where `N` is any cloneable numeric type that can be
/// `ops::AddAssign`ed.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::histogram_sorted_by_val;
///
/// let v = vec![
///     1, 2, 3, 1, 5, 1, 2, 4, 5, 1, 4, 5, 4, 1, 5, 6, 5, 6, 4, 6, 5,
/// ];
/// let h: Vec<(i64, i64)> = histogram_sorted_by_val(v.into_iter());
/// assert_eq!(h, vec![(3, 1), (2, 2), (6, 3), (4, 4), (1, 5), (5, 6)]);
/// ```
pub fn histogram_sorted_by_val<I, N>(it: I) -> Vec<(I::Item, N)>
where
    I: Iterator,
    I::Item: Eq + Hash,
    N: ops::AddAssign<N> + Clone + One + Ord,
{
    sort_by_val(histogram(it))
}

/// Increments a value in a histogram. Panics if that value wasn't initialized.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::increment;
///
/// let mut m = HashMap::from([(1, 2), (3, 4)]);
/// increment(&mut m, &3);
/// assert_eq!(m, HashMap::from([(1, 2), (3, 5)]));
/// ```
pub fn increment<K, V>(m: &mut HashMap<K, V>, k: &K)
where
    K: Eq + Hash,
    V: ops::AddAssign<V> + One,
{
    *(m.get_mut(k).unwrap()) += V::one();
}

/// Decrements a value in a histogram. Panics if that value wasn't initialized.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::decrement;
///
/// let mut m = HashMap::from([(1, 2), (3, 4)]);
/// decrement(&mut m, &3);
/// assert_eq!(m, HashMap::from([(1, 2), (3, 3)]));
/// ```
pub fn decrement<K, V>(m: &mut HashMap<K, V>, k: &K)
where
    K: Eq + Hash,
    V: ops::SubAssign<V> + One,
{
    *(m.get_mut(k).unwrap()) -= V::one();
}

/// Increments a value in a histogram, starting at 0 if it was uninitialized.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::increment_from_0;
///
/// let mut m = HashMap::from([(1, 2), (3, 4)]);
///
/// increment_from_0(&mut m, 1);
/// assert_eq!(m, HashMap::from([(1, 3), (3, 4)]));
///
/// increment_from_0(&mut m, 5);
/// assert_eq!(m, HashMap::from([(1, 3), (3, 4), (5, 1)]));
/// ```
pub fn increment_from_0<K, V>(m: &mut HashMap<K, V>, k: K)
where
    K: Eq + Hash,
    V: ops::AddAssign<V> + One,
{
    m.entry(k)
        .and_modify(|e| *e += V::one())
        .or_insert(V::one());
}

/// Decrements a value in a histogram, starting at 0 if it was uninitialized.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::decrement_from_0;
///
/// let mut m = HashMap::from([(1, 2), (3, 4)]);
///
/// decrement_from_0(&mut m, 1);
/// assert_eq!(m, HashMap::from([(1, 1), (3, 4)]));
///
/// decrement_from_0(&mut m, 5);
/// assert_eq!(m, HashMap::from([(1, 1), (3, 4), (5, -1)]));
/// ```
pub fn decrement_from_0<K, V>(m: &mut HashMap<K, V>, k: K)
where
    K: Eq + Hash,
    V: ops::Sub<V, Output = V> + ops::SubAssign<V> + One + Zero,
{
    m.entry(k)
        .and_modify(|e| *e -= V::one())
        .or_insert(V::zero() - V::one());
}

/// Increments a value in a histogram, and removes the value if it ever reaches 0.
///
/// Returns an error if the value isn't in the histogram.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::increment_and_remove_at_0;
///
/// let mut m = HashMap::from([(1, -2), (3, 4)]);
///
/// increment_and_remove_at_0(&mut m, &1).unwrap();
/// assert_eq!(m, HashMap::from([(1, -1), (3, 4)]));
///
/// increment_and_remove_at_0(&mut m, &1).unwrap();
/// assert_eq!(m, HashMap::from([(3, 4)]));
/// ```
pub fn increment_and_remove_at_0<K, V>(m: &mut HashMap<K, V>, k: &K) -> anyhow::Result<()>
where
    K: Clone + Eq + Hash,
    V: Clone + One + Zero + PartialEq,
{
    modify_and_maybe_remove_after(m, k, |_, v| v.clone() + V::one(), |_, v| *v == V::zero())
}

/// Decrements a value in a histogram, and removes the value if it ever reaches 0.
///
/// Returns an error if the value isn't in the histogram.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::decrement_and_remove_at_0;
///
/// let mut m = HashMap::from([(1, 2), (3, 4)]);
///
/// decrement_and_remove_at_0(&mut m, &1).unwrap();
/// assert_eq!(m, HashMap::from([(1, 1), (3, 4)]));
///
/// decrement_and_remove_at_0(&mut m, &1).unwrap();
/// assert_eq!(m, HashMap::from([(3, 4)]));
/// ```
pub fn decrement_and_remove_at_0<K, V>(m: &mut HashMap<K, V>, k: &K) -> anyhow::Result<()>
where
    K: Clone + Eq + Hash,
    V: Clone + One + Zero + PartialEq + ops::Sub<V, Output = V>,
{
    modify_and_maybe_remove_after(m, k, |_, v| v.clone() - V::one(), |_, v| *v == V::zero())
}

/// Combination of `increment_from_0()` and `increment_and_remove_at_0()`. Prefer one of the others
/// if possible.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::increment_from_0_and_remove_at_0;
///
/// let mut m = HashMap::from([(1, 2), (3, 4), (-5, -1)]);
///
/// increment_from_0_and_remove_at_0(&mut m, 3);
/// assert_eq!(m, HashMap::from([(1, 2), (3, 5), (-5, -1)]));
///
/// increment_from_0_and_remove_at_0(&mut m, 6);
/// assert_eq!(m, HashMap::from([(1, 2), (3, 5), (-5, -1), (6, 1)]));
///
/// increment_from_0_and_remove_at_0(&mut m, -5);
/// assert_eq!(m, HashMap::from([(1, 2), (3, 5), (6, 1)]));
/// ```
pub fn increment_from_0_and_remove_at_0<K, V>(m: &mut HashMap<K, V>, k: K)
where
    K: Clone + Eq + Hash,
    V: ops::AddAssign<V> + PartialEq + One + Zero,
{
    m.entry(k.clone())
        .and_modify(|e| *e += V::one())
        .or_insert(V::one());

    if *m.get(&k).unwrap() == V::zero() {
        m.remove(&k);
    }
}

/// Combination of `decrement_from_0()` and `decrement_and_remove_at_0()`. Prefer one of the others
/// if possible.
///
/// ```
/// use std::collections::HashMap;
/// use aoclib_rs::hash_map::histogram::decrement_from_0_and_remove_at_0;
///
/// let mut m = HashMap::from([(1, -2), (3, -4), (-5, 1)]);
///
/// decrement_from_0_and_remove_at_0(&mut m, 3);
/// assert_eq!(m, HashMap::from([(1, -2), (3, -5), (-5, 1)]));
///
/// decrement_from_0_and_remove_at_0(&mut m, 6);
/// assert_eq!(m, HashMap::from([(1, -2), (3, -5), (-5, 1), (6, -1)]));
///
/// decrement_from_0_and_remove_at_0(&mut m, -5);
/// assert_eq!(m, HashMap::from([(1, -2), (3, -5), (6, -1)]));
/// ```
pub fn decrement_from_0_and_remove_at_0<K, V>(m: &mut HashMap<K, V>, k: K)
where
    K: Clone + Eq + Hash,
    V: PartialEq + ops::Sub<V, Output = V> + ops::SubAssign<V> + One + Zero,
{
    m.entry(k.clone())
        .and_modify(|e| *e -= V::one())
        .or_insert(V::zero() - V::one());

    if *m.get(&k).unwrap() == V::zero() {
        m.remove(&k);
    }
}
