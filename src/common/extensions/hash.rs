use std::{
    collections::{HashMap, HashSet},
    hash::BuildHasher,
};

/// `new`/`with_capacity` for a `HashMap` with any default-constructible
/// hasher (Fx, nohash, ...), which std only provides for `RandomState`.
pub trait HashMapExt {
    fn new() -> Self;
    fn with_capacity(capacity: usize) -> Self;
}

impl<K, V, S: BuildHasher + Default> HashMapExt for HashMap<K, V, S> {
    fn new() -> Self {
        Self::with_hasher(S::default())
    }

    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, S::default())
    }
}

/// `new`/`with_capacity` for a `HashSet` with any default-constructible
/// hasher (Fx, nohash, ...), which std only provides for `RandomState`.
pub trait HashSetExt {
    fn new() -> Self;
    fn with_capacity(capacity: usize) -> Self;
}

impl<T, S: BuildHasher + Default> HashSetExt for HashSet<T, S> {
    fn new() -> Self {
        Self::with_hasher(S::default())
    }

    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, S::default())
    }
}
