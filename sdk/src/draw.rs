//! Drawings in the world for `scene.draw`, whose operations are a list of numbers and one text
//! they point into.

use crate::api::scene;
use crate::api::types::Vec3;

/// Flags of the operations of a [`Drawing`], joined with `|`.
pub mod flags {
    /// Also shows through everything in front of it.
    pub const THROUGH: u32 = 1;
    /// Has the light of its place instead of being fully bright.
    pub const LIT: u32 = 2;
    /// Does not get smaller beyond 8 blocks from the camera.
    pub const CONSTANT: u32 = 4;
    /// Turns slowly about itself.
    pub const TURNING: u32 = 8;
}

/// What a layer of `scene` shows. Positions are in blocks from the origin given to
/// [`Drawing::show`], colors `0xAARRGGBB`.
#[derive(Debug, Clone, Default)]
pub struct Drawing {
    ops: Vec<u32>,
    text: String,
}

impl Drawing {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    fn op(&mut self, code: u32, floats: &[f32]) {
        self.ops.push(code);
        self.ops.extend(floats.iter().map(|v| v.to_bits()));
    }

    fn string(&mut self, text: &str) {
        self.ops.extend([self.text.len() as u32, text.len() as u32]);
        self.text.push_str(text);
    }

    /// `width` is in pixels. Flags: `THROUGH`.
    pub fn line(&mut self, from: [f32; 3], to: [f32; 3], color: u32, width: f32, flags: u32) {
        self.op(1, &[from, to].concat());
        self.ops.extend([color, width.to_bits(), flags]);
    }

    /// The edges of a box. Flags: `THROUGH`.
    pub fn edges(&mut self, min: [f32; 3], max: [f32; 3], color: u32, width: f32, flags: u32) {
        self.op(2, &[min, max].concat());
        self.ops.extend([color, width.to_bits(), flags]);
    }

    /// A box. Flags: `THROUGH`, `LIT`.
    pub fn cuboid(&mut self, min: [f32; 3], max: [f32; 3], color: u32, flags: u32) {
        self.op(3, &[min, max].concat());
        self.ops.extend([color, flags]);
    }

    /// `corners` counter-clockwise from the upper left one; `texture` may be empty. Flags:
    /// `THROUGH`, `LIT`.
    pub fn quad(&mut self, corners: [[f32; 3]; 4], color: u32, flags: u32, texture: &str) {
        self.quad_part(corners, [0.0, 0.0, 1.0, 1.0], color, flags, texture);
    }

    /// Like [`Drawing::quad`] with a part of the texture: u and v of its upper left corner, then
    /// of its lower right one, 0 to 1.
    pub fn quad_part(
        &mut self,
        corners: [[f32; 3]; 4],
        part: [f32; 4],
        color: u32,
        flags: u32,
        texture: &str,
    ) {
        self.op(4, &corners.concat());
        self.ops.extend(part.map(f32::to_bits));
        self.ops.extend([color, flags]);
        self.string(texture);
    }

    /// A picture that faces the camera. Flags: `THROUGH`, `LIT`, `CONSTANT`.
    pub fn picture(
        &mut self,
        middle: [f32; 3],
        size: [f32; 2],
        color: u32,
        flags: u32,
        texture: &str,
    ) {
        let [x, y, z] = middle;
        self.op(5, &[x, y, z, size[0], size[1]]);
        self.ops.extend([color, flags]);
        self.string(texture);
    }

    /// Text that faces the camera: its color and the one behind it. A scale of 1 is as big as a
    /// name over a player. Flags: `THROUGH`, `LIT`, `CONSTANT`.
    pub fn label(
        &mut self,
        middle: [f32; 3],
        scale: f32,
        colors: [u32; 2],
        flags: u32,
        text: &str,
    ) {
        let [x, y, z] = middle;
        self.op(6, &[x, y, z, scale]);
        self.ops.extend([colors[0], colors[1], flags]);
        self.string(text);
    }

    /// An item, turned by `degrees` about the y axis. Flags: `THROUGH` (since 0.4.59, then fully
    /// bright), `LIT`, `TURNING`.
    pub fn item(&mut self, middle: [f32; 3], size: f32, degrees: f32, flags: u32, item: &str) {
        let [x, y, z] = middle;
        self.op(7, &[x, y, z, size, degrees]);
        self.ops.push(flags);
        self.string(item);
    }

    /// A block: `minecraft:oak_stairs[facing=east]`. Flags: `THROUGH` (since 0.4.59, then fully
    /// bright), `LIT`.
    pub fn block(&mut self, min: [f32; 3], size: f32, flags: u32, block: &str) {
        let [x, y, z] = min;
        self.op(8, &[x, y, z, size]);
        self.ops.push(flags);
        self.string(block);
    }

    /// Text on a plane (API 0.4.138): its lines run along `right`, its top is towards `up`, and it is
    /// seen from the side that `right × up` points to, as the amount on a storage monitor of AE2.
    /// A scale of 1 is as big as a name over a player. Flags: `THROUGH`, `LIT`.
    pub fn flat_label(
        &mut self,
        middle: [f32; 3],
        [right, up]: [[f32; 3]; 2],
        scale: f32,
        colors: [u32; 2],
        flags: u32,
        text: &str,
    ) {
        self.op(9, &[middle, right, up].concat());
        self.ops
            .extend([scale.to_bits(), colors[0], colors[1], flags]);
        self.string(text);
    }

    /// An item on a plane as in a slot of a menu (API 0.4.138): `size` blocks wide, just in front of
    /// it on the side that `right × up` points to, as the thing on a storage monitor of AE2.
    /// Flags: `THROUGH`, `LIT`.
    pub fn flat_item(
        &mut self,
        middle: [f32; 3],
        [right, up]: [[f32; 3]; 2],
        size: f32,
        flags: u32,
        item: &str,
    ) {
        self.op(10, &[middle, right, up].concat());
        self.ops.extend([size.to_bits(), flags]);
        self.string(item);
    }

    /// Puts the drawing on one of the mod's 64 layers in place of what was there; an empty one
    /// clears it. `origin` is where the positions count from.
    pub fn show(&self, layer: u32, dimension: &str, origin: Vec3) -> Result<(), String> {
        scene::draw(layer, dimension, origin, &self.ops, &self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations_are_numbers_and_one_text() {
        let mut drawing = Drawing::new();
        drawing.block([0.0; 3], 1.0, flags::LIT, "a:b");
        drawing.label([1.0; 3], 2.0, [3, 4], flags::THROUGH, "hi");
        let (one, two) = (1f32.to_bits(), 2f32.to_bits());
        let block = [8, 0, 0, 0, one, flags::LIT, 0, 3];
        let label = [6, one, one, one, two, 3, 4, flags::THROUGH, 3, 2];
        assert_eq!(drawing.ops, [&block[..], &label[..]].concat());
        assert_eq!(drawing.text, "a:bhi");
    }

    #[test]
    fn flat_things_have_two_directions() {
        let mut drawing = Drawing::new();
        let plane = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        drawing.flat_label([0.0; 3], plane, 0.5, [7, 8], flags::LIT, "9");
        drawing.flat_item([0.0; 3], plane, 0.25, 0, "a:b");
        let (one, zero) = (1f32.to_bits(), 0f32.to_bits());
        let axes = [zero, zero, zero, one, zero, zero, zero, one, zero];
        let label = [&[9][..], &axes, &[0.5f32.to_bits(), 7, 8, flags::LIT, 0, 1]].concat();
        let item = [&[10][..], &axes, &[0.25f32.to_bits(), 0, 1, 3]].concat();
        assert_eq!(drawing.ops, [label, item].concat());
        assert_eq!(drawing.text, "9a:b");
    }
}
