pub mod histogram;

use std::{collections::HashMap, hash::Hash};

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
