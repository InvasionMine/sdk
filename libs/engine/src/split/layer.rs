//! Maps several threads read at once while each writes down changes of its own.
//!
//! Parts of a world that cannot reach each other may tick at the same time. Each then has a [`Layer`] over the map of the whole world: it reads what was there when the
//! parts split up, and keeps what it changed to itself. When all are done the changes go into the
//! map of the world, one part after another, so the outcome does not depend on which thread was
//! faster. While nothing is split a layer is the plain map.

use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hash};
use std::sync::Arc;

use super::hash::{FxBuild, FxHashSet};

/// The land a part of the world has to itself: squares of 4×4 chunks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Area(Arc<FxHashSet<(i32, i32)>>);

impl Area {
    /// How many blocks a square has along x and z, as a power of two.
    pub const SQUARE_BITS: i32 = 6;

    /// The land of these squares; the first one begins at block 0.
    pub fn of(squares: impl IntoIterator<Item = (i32, i32)>) -> Self {
        Self(Arc::new(squares.into_iter().collect()))
    }

    /// Whether the chunk is in it.
    pub fn has(&self, (x, z): (i32, i32)) -> bool {
        let shift = Self::SQUARE_BITS - 4;
        self.0.contains(&(x >> shift, z >> shift))
    }
}

/// A map that may lie over another one, which is shared and stays as it is.
#[derive(Debug, Clone)]
pub struct Layer<K, V, S = FxBuild> {
    /// What lies below, while the world is split.
    base: Option<Arc<HashMap<K, V, S>>>,
    own: HashMap<K, V, S>,
    /// What is below and is gone here.
    gone: HashSet<K, S>,
}

impl<K, V, S: Default> Default for Layer<K, V, S> {
    fn default() -> Self {
        Self {
            base: None,
            own: HashMap::default(),
            gone: HashSet::default(),
        }
    }
}

impl<K, V, S> From<HashMap<K, V, S>> for Layer<K, V, S>
where
    S: Default,
{
    fn from(own: HashMap<K, V, S>) -> Self {
        Self {
            own,
            ..Self::default()
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone, S: BuildHasher + Default + Clone> Layer<K, V, S> {
    fn below<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let below = self.base.as_ref()?.get(key)?;
        (self.gone.is_empty() || !self.gone.contains(key)).then_some(below)
    }

    #[inline]
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        match &self.base {
            None => self.own.get(key),
            // Mostly a part has changed nothing yet.
            Some(base) if self.own.is_empty() && self.gone.is_empty() => base.get(key),
            Some(_) => self.own.get(key).or_else(|| self.below(key)),
        }
    }

    #[inline]
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.get(key).is_some()
    }

    /// Copies what is below for a key that has nothing here.
    fn bring_up(&mut self, key: &K) {
        if self.base.is_some() && !self.own.contains_key(key) {
            if let Some(value) = self.below(key).cloned() {
                self.own.insert(key.clone(), value);
            }
        }
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.bring_up(key);
        self.own.get_mut(key)
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let below = match self.base {
            Some(_) if !self.own.contains_key(&key) => self.below(&key).cloned(),
            _ => None,
        };
        if !self.gone.is_empty() {
            self.gone.remove(&key);
        }
        self.own.insert(key, value).or(below)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let own = self.own.remove(key);
        let Some(base) = &self.base else {
            return own;
        };
        let Some(below) = base.get(key) else {
            return own;
        };
        let was = own.or_else(|| (!self.gone.contains(key)).then(|| below.clone()));
        self.gone.insert(key.clone());
        was
    }

    /// The value of a key, made first when there is none.
    pub fn or_insert_with(&mut self, key: K, make: impl FnOnce() -> V) -> &mut V {
        self.bring_up(&key);
        self.gone.remove(&key);
        self.own.entry(key).or_insert_with(make)
    }

    pub fn or_default(&mut self, key: K) -> &mut V
    where
        V: Default,
    {
        self.or_insert_with(key, V::default)
    }

    pub fn is_empty(&self) -> bool {
        self.own.is_empty()
            && match &self.base {
                None => true,
                Some(base) if self.gone.is_empty() => base.is_empty(),
                Some(_) => self.iter().next().is_none(),
            }
    }

    pub fn len(&self) -> usize {
        match self.base {
            None => self.own.len(),
            Some(_) => self.iter().count(),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        let below = self.base.iter().flat_map(|base| base.iter());
        let seen = |key: &K| !self.own.contains_key(key) && !self.gone.contains(key);
        self.own.iter().chain(below.filter(move |(k, _)| seen(k)))
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        if self.base.is_some() {
            let below: Vec<K> = self.keys().cloned().collect();
            below.iter().for_each(|key| self.bring_up(key));
            let gone: Vec<K> = (self.own.iter_mut())
                .filter_map(|(k, v)| (!keep(k, v)).then(|| k.clone()))
                .collect();
            gone.iter().for_each(|key| drop(self.remove(key)));
            return;
        }
        self.own.retain(keep);
    }

    pub fn clear(&mut self) {
        self.own.clear();
        self.gone.clear();
        self.base = None;
    }

    /// Splits up: what is here goes below, and the layer that comes back lies over it too.
    pub fn fork(&mut self) -> Self {
        if self.base.is_none() || !self.own.is_empty() || !self.gone.is_empty() {
            self.settle();
            self.base = Some(Arc::new(std::mem::take(&mut self.own)));
        }
        Self {
            base: self.base.clone(),
            ..Self::default()
        }
    }

    /// What a layer from [`Self::fork`] changed is changed here too.
    pub fn absorb(&mut self, fork: Self) {
        for key in fork.gone {
            self.remove(&key);
        }
        for (key, value) in fork.own {
            self.insert(key, value);
        }
    }

    /// No longer split: the layer is a plain map again. All its forks must be gone, else what is
    /// below is copied.
    pub fn settle(&mut self) {
        let Some(base) = self.base.take() else {
            return;
        };
        let changed = std::mem::take(&mut self.own);
        self.own = match Arc::try_unwrap(base) {
            Ok(map) => map,
            Err(shared) => HashMap::clone(&shared),
        };
        for key in self.gone.drain() {
            self.own.remove(&key);
        }
        self.own.extend(changed);
    }

    /// Forgets changes: of what was put in or changed since the fork only what `keep` wants stays so.
    pub fn retain_changed(&mut self, keep: impl FnMut(&K, &mut V) -> bool) {
        self.own.retain(keep);
    }

    /// What was put in or changed since the fork.
    pub fn changed_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.own.iter_mut()
    }
}

/// As of a map: there must be something for the key.
impl<K, V, S> std::ops::Index<&K> for Layer<K, V, S>
where
    K: Eq + Hash + Clone,
    V: Clone,
    S: BuildHasher + Default + Clone,
{
    type Output = V;

    fn index(&self, key: &K) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

impl<K, V, S> PartialEq for Layer<K, V, S>
where
    K: Eq + Hash + Clone,
    V: Clone + PartialEq,
    S: BuildHasher + Default + Clone,
{
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

/// The same for a set.
#[derive(Debug, Clone)]
pub struct LayerSet<K, S = FxBuild>(Layer<K, (), S>);

impl<K, S: Default> Default for LayerSet<K, S> {
    fn default() -> Self {
        Self(Layer::default())
    }
}

impl<K: Eq + Hash + Clone, S: BuildHasher + Default + Clone> LayerSet<K, S> {
    #[inline]
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.0.contains_key(key)
    }

    /// Whether it was not there.
    pub fn insert(&mut self, key: K) -> bool {
        // Most are there already, and a layer need not be written then.
        !self.0.contains_key(&key) && self.0.insert(key, ()).is_none()
    }

    /// Whether it was there.
    pub fn remove(&mut self, key: &K) -> bool {
        self.0.remove(key).is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &K> {
        self.0.keys()
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&K) -> bool) {
        self.0.retain(|key, ()| keep(key));
    }

    pub fn fork(&mut self) -> Self {
        Self(self.0.fork())
    }

    pub fn absorb(&mut self, fork: Self) {
        self.0.absorb(fork.0);
    }

    pub fn settle(&mut self) {
        self.0.settle();
    }
}

impl<K: Eq + Hash, S: BuildHasher + Default + Clone> FromIterator<K> for LayerSet<K, S> {
    fn from_iter<I: IntoIterator<Item = K>>(keys: I) -> Self {
        let own: HashMap<K, (), S> = keys.into_iter().map(|key| (key, ())).collect();
        Self(Layer::from(own))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(layer: &Layer<i32, i32>) -> Vec<(i32, i32)> {
        let mut all: Vec<(i32, i32)> = layer.iter().map(|(k, v)| (*k, *v)).collect();
        all.sort_unstable();
        assert_eq!(all.len(), layer.len());
        assert_eq!(all.is_empty(), layer.is_empty());
        all
    }

    /// Whatever is done to a layer, it answers as a plain map does, and so does the one it came
    /// from once it has taken its changes.
    #[test]
    fn a_fork_behaves_like_a_map() {
        let mut whole = Layer::<i32, i32>::default();
        let mut plain = std::collections::BTreeMap::new();
        for key in 0..40 {
            whole.insert(key, key * 10);
            plain.insert(key, key * 10);
        }
        for round in 0..6 {
            let before = sorted(&whole);
            let mut fork = whole.fork();
            let mut step = 7 + round;
            for _ in 0..200 {
                step = (step * 1103 + 12_345) % 65_536;
                let key = step / 8 % 60;
                match step % 8 {
                    0 | 1 => assert_eq!(fork.insert(key, step), plain.insert(key, step)),
                    2 | 3 => assert_eq!(fork.remove(&key), plain.remove(&key)),
                    4 => {
                        let (a, b) = (fork.get_mut(&key), plain.get_mut(&key));
                        assert_eq!(a.as_deref(), b.as_deref());
                        a.into_iter().chain(b).for_each(|v| *v += 1);
                    }
                    5 => {
                        let a = *fork.or_insert_with(key, || 5);
                        assert_eq!(a, *plain.entry(key).or_insert(5));
                    }
                    6 if step % 5 == 0 => {
                        fork.retain(|k, v| (*k + *v) % 3 != 0);
                        plain.retain(|k, v| (*k + *v) % 3 != 0);
                    }
                    _ => assert_eq!(fork.get(&key), plain.get(&key)),
                }
                assert_eq!(fork.contains_key(&key), plain.contains_key(&key));
            }
            let wanted: Vec<(i32, i32)> = plain.iter().map(|(k, v)| (*k, *v)).collect();
            assert_eq!(sorted(&fork), wanted);
            assert_eq!(sorted(&whole), before, "the others see nothing of it");
            whole.absorb(fork);
            assert_eq!(sorted(&whole), wanted);
            if round % 2 == 0 {
                whole.settle();
                assert!(whole.base.is_none());
                assert_eq!(sorted(&whole), wanted);
            }
        }
    }

    #[test]
    fn forks_change_different_keys_and_all_of_it_counts() {
        let mut whole: LayerSet<i32> = (0..10).collect();
        let mut forks: Vec<LayerSet<i32>> = (0..3).map(|_| whole.fork()).collect();
        for (i, fork) in forks.iter_mut().enumerate() {
            let i = i as i32;
            assert!(fork.remove(&i) && !fork.remove(&i));
            assert!(fork.insert(100 + i) && !fork.insert(5));
        }
        forks.into_iter().for_each(|fork| whole.absorb(fork));
        whole.settle();
        let mut all: Vec<i32> = whole.iter().copied().collect();
        all.sort_unstable();
        assert_eq!(all, [3, 4, 5, 6, 7, 8, 9, 100, 101, 102]);
    }
}
