//! A world split into parts that tick at the same time.
//!
//! Nothing in a world reaches further than so many blocks within a tick. Parts of it that are
//! further apart may tick on different threads, if each writes only into its own land ([`Area`]) and
//! reads what the others had when they split up. [`Layer`] is the map that does this. Who makes the parts and
//! runs them is the server's business.

mod hash;
mod layer;

pub use hash::{FxBuild, FxHashMap, FxHashSet, FxHasher};
pub use layer::{Area, Layer, LayerSet};
