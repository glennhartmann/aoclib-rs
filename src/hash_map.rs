pub mod histogram;

use std::collections::HashMap;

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
