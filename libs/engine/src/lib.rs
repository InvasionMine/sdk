//! Open parts of the [Tachyon](https://gitlab.com/invasion-mc/sdk) engine. The engine itself uses them as they are
//! here.
//!
//! - [`nbt`]: the binary format of Minecraft's saves and of some of its packets, with limits against hostile data;
//! - [`obj`]: Wavefront OBJ models as textured faces of four corners;
//! - [`split`]: maps for a world whose parts tick on several threads: everyone reads what was there, keeps what it
//!   changed to itself, and the outcome does not depend on which thread was faster.

pub mod nbt;
pub mod obj;
pub mod split;

/// The example of the README runs with the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
