//! Drawings in the world for `scene.draw`, whose operations are a list of numbers and one text
//! they point into.

use std::hash::{DefaultHasher, Hash, Hasher};

use crate::api::scene;
use crate::api::types::{ItemStack, Vec3};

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
    /// Its color is added to what is behind it (API 0.4.150). With [`THROUGH`] also through
    /// everything in front of it, fully bright and without fog (API 0.4.221).
    pub const GLOWS: u32 = 16;
    /// Shows only where something is in front of it (API 0.4.174).
    pub const HIDDEN: u32 = 32;
    /// Shows under water, ice and stained glass as blocks do (API 0.4.229): it is drawn before them, and
    /// they color it. Without it they hide what is behind them. [`THROUGH`], [`HIDDEN`] and [`GLOWS`]
    /// come first.
    pub const UNDER: u32 = 64;
    /// Has no fog where it is fully bright (API 0.4.229), as what mods for Minecraft draw with the shader
    /// `position_color`: under water it keeps its color. Not for a beam whose texture repeats.
    pub const CLEAR: u32 = 128;
    /// Does not show while the player hides the interface with F1 (API 0.4.232), as the outline of the
    /// block looked at: marks and labels on what the player looks at. For every operation.
    pub const WITH_HUD: u32 = 256;
    /// Drawn after what [`GLOWS`], so that it covers that too (API 0.4.232): a pane in front of lights,
    /// the picture of a wall in front of stars. It hides nothing behind it from what is drawn later.
    pub const OVER: u32 = 512;
    /// Glints as an enchanted item does (API 0.4.244): quads and boxes.
    pub const GLINTS: u32 = 1024;
    /// Stands upright and turns to the camera only about the vertical of its place, with the body it is on
    /// (API 0.4.251): a flame, a jet of water. For [`Drawing::moving_picture`](super::Drawing::moving_picture).
    pub const UPRIGHT: u32 = 2048;
    /// Its color lies on what is behind it as soft light (API 0.4.251): lighter than half gray makes that
    /// lighter, darker makes it darker, and what is seen keeps its own colors. The heat on a wall, a stain
    /// of light. [`THROUGH`], [`HIDDEN`] and [`GLOWS`] come first. With a shader pack it does not show.
    pub const SOFT: u32 = 4096;
}

/// Where an end of a beam is, or what a drawing follows (API 0.4.150): a place, or an entity by its UUID
/// with an offset in blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hook<'a> {
    /// A place from the origin of the drawing.
    At([f32; 3]),
    Feet(&'a str, [f32; 3]),
    Eyes(&'a str, [f32; 3]),
    Hand(&'a str, [f32; 3]),
    OffHand(&'a str, [f32; 3]),
    /// What the entity looks at: the first block up to so many blocks from its eyes.
    Aim(&'a str, f32),
    /// The eyes of the entity with an offset that turns with its look (API 0.4.232): x to its left, y up, z
    /// ahead, as the axes of the world for somebody who looks south. For what is a wand in a hand.
    Sight(&'a str, [f32; 3]),
    /// The feet of the entity with an offset that turns with its body in the same way (API 0.4.232): for
    /// what is on its back. A minecart is as it is drawn (API 0.4.259): on its track, tilted and rocked with it.
    Body(&'a str, [f32; 3]),
}

/// How a [`Drawing::beam`] looks (API 0.4.150).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamLook<'a> {
    /// In blocks.
    pub width: f32,
    /// Blocks one length of the texture takes; 0 stretches it over the whole beam.
    pub length: f32,
    /// Lengths of the texture it runs on in a second, from the first end.
    pub speed: f32,
    pub color: u32,
    /// `THROUGH`, `GLOWS`, `UNDER`, `CLEAR`.
    pub flags: u32,
    /// May be empty.
    pub texture: &'a str,
}

/// A strip of frames, one under another, for [`Drawing::moving_picture`] (API 0.4.150).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frames {
    pub count: u32,
    /// Ticks of each.
    pub ticks: f32,
    /// Degrees the picture turns in a second.
    pub spin: f32,
}

/// How the texture of a [`Drawing::tiled`] quad lies on its plane (API 0.4.232).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tiles<'a> {
    /// Blocks the plane is behind the quad, which is a window to it: near the quad the eye sees far
    /// along it, and what is on it goes with the eye. With 0 the texture is on the quad itself.
    pub depth: f32,
    /// What u and v get for a block along x, y and z: `[0.25, 0.0, 0.0]` is a repeat of the texture
    /// for four blocks along x. Turned and mirrored textures have more numbers and minuses here.
    pub across: [f32; 3],
    pub along: [f32; 3],
    /// u and v where the positions of the drawing count from.
    pub start: [f32; 2],
    /// Repeats that u and v get in a second.
    pub run: [f32; 2],
    pub texture: &'a str,
}

/// A point of a [`Drawing::strip`] (API 0.4.232).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripPoint {
    /// Where the ribbon has its two edges.
    pub sides: [[f32; 3]; 2],
    /// How far along the texture it is, in lengths of it: u, which repeats.
    pub along: f32,
    /// v of the texture at the two edges, 0 to 1: `[0.0, 1.0]` is all of it. Other numbers show a part or
    /// skew the picture, as the two triangles of an old `GL_QUADS` did where one of its ends is wider.
    pub across: [f32; 2],
    /// Goes over to that of the next point.
    pub color: u32,
}

impl Default for StripPoint {
    /// All of the texture from edge to edge, in white.
    fn default() -> Self {
        Self {
            sides: [[0.0; 3]; 2],
            along: 0.0,
            across: [0.0, 1.0],
            color: 0xFFFF_FFFF,
        }
    }
}

/// What the model of a [`Drawing::tinted_item`] is shown as (API 0.4.259).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemShown {
    /// As it is, in its block.
    Bare,
    /// As in an item frame.
    Fixed,
    /// As it lies on the ground.
    Ground,
}

/// How a [`Drawing::jet`] burns (API 0.4.244).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JetShape {
    /// Four corners, wide in the middle: fire.
    Square,
    /// Round and thin: a needle.
    Round,
    /// Four corners and hollow: ions.
    Sheath,
}

/// The flame of an engine (API 0.4.244). The shader is the client's: by the color it burns blue (more blue than red and
/// more green than red), like plasma (more blue than red and green) or like fire (any other).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jet {
    /// Where it begins.
    pub at: [f32; 3],
    /// Which way it burns, of any length.
    pub way: [f32; 3],
    pub shape: JetShape,
    /// 0 to 1.
    pub power: f32,
    /// In blocks.
    pub length: f32,
    pub radius: f32,
    pub color: u32,
}

/// How a [`Drawing::wake`] looks (API 0.4.244).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WakeLook {
    /// Half its width in blocks where it is new.
    pub radius: f32,
    pub color: u32,
    /// The same of a brighter ribbon in it; 0 for none.
    pub core: f32,
    pub core_color: u32,
    /// Ticks until a point of it is gone.
    pub life: f32,
}

/// A point of a [`Drawing::wake`] (API 0.4.244): what an engine blew out there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WakePoint {
    pub at: [f32; 3],
    /// How far it is carried on in a tick, by the speed the engine had.
    pub carried: [f32; 3],
    /// Which way it was blown and how far in its first tick.
    pub way: [f32; 3],
    pub step: f32,
    /// What part of a step is left in the next, 0 to 1.
    pub keeps: f32,
    /// In ticks, when the layer has gone over to this drawing ([`Drawing::glide`]).
    pub age: f32,
}

/// Points of one operation 23 at most.
const MOST_WAKE: usize = 64;

/// Points of one operation 16 at most.
const MOST_POINTS: usize = 1024;

/// What a layer of `scene` shows. Positions are in blocks from the origin given to
/// [`Drawing::show`], colors `0xAARRGGBB`.
#[derive(Debug, Clone, Default)]
pub struct Drawing {
    ops: Vec<u32>,
    text: String,
    /// The part that begins with the next operation.
    part: Option<u64>,
}

impl Drawing {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Begins a part of the drawing (API 0.4.232) and names it by something that stays the same from tick
    /// to tick: a place, the UUID of a mob. [`Drawing::glide`] finds the parts of the last drawing by
    /// their names, so a thing that comes, goes or changes its look does not stop the motion of the
    /// others. A part counts from the origin again, whatever the one before it followed, and lasts up
    /// to the next one. One in which nothing is drawn leaves no trace.
    pub fn part(&mut self, name: impl Hash) {
        let mut hasher = DefaultHasher::new();
        name.hash(&mut hasher);
        self.part = Some(hasher.finish());
    }

    /// What comes after it, up to the next `home` or [`Drawing::part`], counts from this place of the level
    /// instead of the origin (API 0.4.244), as beams and what follows the origin do. It may be as far away as
    /// it likes: name one near to what is drawn. In the plot of a living body (`physics`) it is seen where
    /// that body is, and all of it goes and turns with it.
    pub fn home(&mut self, at: [f64; 3]) {
        self.code(20);
        let words = |v: f64| [v.to_bits() as u32, (v.to_bits() >> 32) as u32];
        self.ops.extend(at.into_iter().flat_map(words));
    }

    fn code(&mut self, code: u32) {
        if let Some(part) = self.part.take() {
            self.ops.extend([18, part as u32, (part >> 32) as u32]);
        }
        self.ops.push(code);
    }

    fn op(&mut self, code: u32, floats: &[f32]) {
        self.code(code);
        self.ops.extend(floats.iter().map(|v| v.to_bits()));
    }

    /// Where the text of an operation is and how long. What is there already is not added again: the
    /// texture of a thousand quads goes to the host once.
    fn string(&mut self, text: &str) {
        let at = self.text.find(text).unwrap_or_else(|| {
            self.text.push_str(text);
            self.text.len() - text.len()
        });
        self.ops.extend([at as u32, text.len() as u32]);
    }

    /// `width` is in pixels. Flags: `THROUGH`, `GLOWS`, `HIDDEN`, `UNDER`, `CLEAR`.
    pub fn line(&mut self, from: [f32; 3], to: [f32; 3], color: u32, width: f32, flags: u32) {
        self.op(1, &[from, to].concat());
        self.ops.extend([color, width.to_bits(), flags]);
    }

    /// [`Drawing::line`] that goes over from the first color into the other (API 0.4.251), as one that fades away.
    pub fn fading_line(
        &mut self,
        from: [f32; 3],
        to: [f32; 3],
        colors: [u32; 2],
        width: f32,
        flags: u32,
    ) {
        self.op(25, &[from, to].concat());
        self.ops
            .extend([colors[0], colors[1], width.to_bits(), flags]);
    }

    /// The edges of a box. Flags: `THROUGH`, `GLOWS`, `HIDDEN`, `UNDER`, `CLEAR`.
    pub fn edges(&mut self, min: [f32; 3], max: [f32; 3], color: u32, width: f32, flags: u32) {
        self.op(2, &[min, max].concat());
        self.ops.extend([color, width.to_bits(), flags]);
    }

    /// A box. Flags: `THROUGH`, `LIT`, `GLOWS`, `HIDDEN`, `UNDER`, `CLEAR`.
    pub fn cuboid(&mut self, min: [f32; 3], max: [f32; 3], color: u32, flags: u32) {
        self.op(3, &[min, max].concat());
        self.ops.extend([color, flags]);
    }

    /// `corners` counter-clockwise from the upper left one; `texture` may be empty. Flags:
    /// `THROUGH`, `LIT`, `GLOWS`, `HIDDEN`, `UNDER`, `CLEAR`, `SOFT`.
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

    /// A quad whose texture repeats both ways, on it or some blocks behind it (API 0.4.232): walls with
    /// one texture over many blocks, and with several layers of it the depth of an end portal, which
    /// goes with the eye. `corners` counter-clockwise from the upper left one, flat. Flags: `THROUGH`,
    /// `LIT`, `GLOWS`, `HIDDEN`.
    pub fn tiled(&mut self, corners: [[f32; 3]; 4], tiles: Tiles<'_>, color: u32, flags: u32) {
        self.op(15, &corners.concat());
        self.ops.push(tiles.depth.to_bits());
        let lies = [&tiles.across[..], &tiles.along, &tiles.start, &tiles.run].concat();
        self.ops.extend(lies.into_iter().map(f32::to_bits));
        self.ops.extend([color, flags]);
        self.string(tiles.texture);
    }

    /// A ribbon through points (API 0.4.232), seen from both sides, as `GL_TRIANGLE_STRIP` drew one: a
    /// trail that fades, a bolt. With fewer than two points nothing. Flags: `THROUGH`, `LIT`, `GLOWS`,
    /// `HIDDEN`.
    pub fn strip(&mut self, points: &[StripPoint], flags: u32, texture: &str) {
        for piece in pieces(points) {
            self.code(16);
            self.ops.push(piece.len() as u32);
            for point in piece {
                self.point(point);
            }
            self.ops.push(flags);
            self.string(texture);
        }
    }

    /// A ribbon between two ends (API 0.4.232), which move with what they hang on in every frame: the
    /// waving line from a node to the wand that drinks from it. A point has the part of the way from
    /// the first end, 0 to 1, and its sides count from that place on the straight line. Flags as with
    /// [`Drawing::strip`].
    pub fn strip_between(
        &mut self,
        [from, to]: [Hook<'_>; 2],
        points: &[(f32, StripPoint)],
        flags: u32,
        texture: &str,
    ) {
        for piece in pieces(points) {
            self.code(17);
            self.hook(from);
            self.hook(to);
            self.ops.push(piece.len() as u32);
            for (part, point) in piece {
                self.ops.push(part.to_bits());
                self.point(point);
            }
            self.ops.push(flags);
            self.string(texture);
        }
    }

    fn point(&mut self, point: &StripPoint) {
        let sides = point.sides.concat();
        self.ops.extend(sides.iter().map(|v| v.to_bits()));
        let [first, second] = point.across.map(f32::to_bits);
        self.ops
            .extend([point.along.to_bits(), first, second, point.color]);
    }

    /// A picture that faces the camera. Flags: `THROUGH`, `LIT`, `CONSTANT`, `GLOWS`, `HIDDEN`,
    /// `UNDER`, `CLEAR`.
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

    /// A stack (API 0.4.232), as [`Drawing::item`] draws an item: with what its components change, such as
    /// the parts of a wand, the colour of a potion or the glint. Its count does not show. Give it the
    /// components its look depends on and no more: every other text is another stack to the client.
    pub fn stack(
        &mut self,
        middle: [f32; 3],
        size: f32,
        degrees: f32,
        flags: u32,
        stack: &ItemStack,
    ) {
        self.item(middle, size, degrees, flags, &described(stack));
    }

    /// [`Drawing::stack`] turned about its middle by a quaternion x, y, z, w (API 0.4.251): what tumbles through the
    /// air.
    pub fn turned_stack(
        &mut self,
        middle: [f32; 3],
        size: f32,
        turn: [f32; 4],
        flags: u32,
        stack: &ItemStack,
    ) {
        self.op(24, &middle);
        self.ops.push(size.to_bits());
        self.ops.extend(turn.map(f32::to_bits));
        self.ops.push(flags);
        self.string(&described(stack));
    }

    /// A block: `minecraft:oak_stairs[facing=east]`. Flags: `THROUGH` (since 0.4.59, then fully
    /// bright), `LIT`.
    pub fn block(&mut self, min: [f32; 3], size: f32, flags: u32, block: &str) {
        let [x, y, z] = min;
        self.op(8, &[x, y, z, size]);
        self.ops.push(flags);
        self.string(block);
    }

    /// A block whose colors are multiplied by `color` and which is as see-through as its alpha says (API 0.4.244):
    /// the ghost of a block that is not there yet. Flags: `THROUGH` (then fully bright), `LIT`.
    pub fn tinted_block(&mut self, min: [f32; 3], size: f32, color: u32, flags: u32, block: &str) {
        let [x, y, z] = min;
        self.op(19, &[x, y, z, size]);
        self.ops.extend([color, flags]);
        self.string(block);
    }

    /// [`Drawing::tinted_block`] turned about its middle by a quaternion x, y, z, w (API 0.4.244): what tumbles
    /// through the air. `min` is its lower corner before it turns.
    pub fn turned_block(
        &mut self,
        min: [f32; 3],
        size: f32,
        turn: [f32; 4],
        color: u32,
        flags: u32,
        block: &str,
    ) {
        self.op(21, &min);
        self.ops.extend([size.to_bits(), color]);
        self.ops.extend(turn.map(f32::to_bits));
        self.ops.push(flags);
        self.string(block);
    }

    /// An item (or a stack, as [`Drawing::stack`] writes one) turned about its middle by a quaternion x, y, z, w, its
    /// colors multiplied by `color` and as see-through as the alpha of that says (API 0.4.259): the ghost of a thing
    /// that is not there yet. `size` is as large as its block is drawn; `shown` is what its model is shown as.
    /// Flags: `THROUGH` (then fully bright), `LIT`.
    pub fn tinted_item(
        &mut self,
        middle: [f32; 3],
        size: f32,
        turn: [f32; 4],
        color: u32,
        (shown, flags): (ItemShown, u32),
        item: &str,
    ) {
        self.op(26, &middle);
        self.ops.extend([size.to_bits(), color]);
        self.ops.extend(turn.map(f32::to_bits));
        self.ops.extend([shown as u32, flags]);
        self.string(item);
    }

    /// A stack as [`Drawing::tinted_item`] draws an item (API 0.4.259), with the looks of its components.
    pub fn tinted_stack(
        &mut self,
        middle: [f32; 3],
        size: f32,
        turn: [f32; 4],
        color: u32,
        how: (ItemShown, u32),
        stack: &ItemStack,
    ) {
        self.tinted_item(middle, size, turn, color, how, &described(stack));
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

    /// A stack on a plane (API 0.4.232), as [`Drawing::flat_item`] draws an item and [`Drawing::stack`] a
    /// stack.
    pub fn flat_stack(
        &mut self,
        middle: [f32; 3],
        plane: [[f32; 3]; 2],
        size: f32,
        flags: u32,
        stack: &ItemStack,
    ) {
        self.flat_item(middle, plane, size, flags, &described(stack));
    }

    fn hook(&mut self, hook: Hook<'_>) {
        let (code, entity, place) = match hook {
            Hook::At(place) => (0, "", place),
            Hook::Feet(entity, offset) => (1, entity, offset),
            Hook::Eyes(entity, offset) => (2, entity, offset),
            Hook::Hand(entity, offset) => (3, entity, offset),
            Hook::OffHand(entity, offset) => (4, entity, offset),
            Hook::Aim(entity, reach) => (5, entity, [reach, 0.0, 0.0]),
            Hook::Sight(entity, offset) => (6, entity, offset),
            Hook::Body(entity, offset) => (7, entity, offset),
        };
        self.ops.push(code);
        self.string(entity);
        self.ops.extend(place.map(f32::to_bits));
    }

    /// A ribbon between two ends that faces the camera (API 0.4.150), as the beam of a wand. Ends on
    /// entities move with them in every frame.
    pub fn beam(&mut self, from: Hook<'_>, to: Hook<'_>, look: BeamLook<'_>) {
        self.code(11);
        self.hook(from);
        self.hook(to);
        let sizes = [look.width, look.length, look.speed];
        self.ops.extend(sizes.map(f32::to_bits));
        self.ops.extend([look.color, look.flags]);
        self.string(look.texture);
    }

    /// What is drawn after it counts its positions from there (API 0.4.150) and moves along, until the
    /// next `follow`; `Hook::At([0.0; 3])` goes back to the origin. With [`Hook::Sight`] and
    /// [`Hook::Body`] it turns along too, all but what faces the camera and the ends of beams: x to
    /// their left, y up, z ahead.
    pub fn follow(&mut self, hook: Hook<'_>) {
        self.code(12);
        self.hook(hook);
    }

    /// What is drawn after it, until the next `follow` or `on_item`, lies on the item an entity holds
    /// (API 0.4.153) and tilts and swings with it in the first person and on its body: the readings of a
    /// scanner. `item` is the id of the item it is for, empty for any. Positions and sizes are parts
    /// of the cell of the item's model: x to the right, y up, z to the front, all 0 to 1; the front
    /// of a flat item is at z 0.53. Shows [`Drawing::quad`], `cuboid`, `picture`, `moving_picture`,
    /// `label`, `flat_label` and `flat_item`; those that face the camera face the front of the item.
    /// The holder may be an item frame (API 0.4.244), with `off_hand` false.
    pub fn on_item(&mut self, holder: &str, off_hand: bool, item: &str) {
        self.code(14);
        self.string(holder);
        self.ops.push(off_hand.into());
        self.string(item);
    }

    /// [`Drawing::picture`] out of a strip of frames (API 0.4.150). Flags: `THROUGH`, `LIT`, `CONSTANT`,
    /// `GLOWS`, `HIDDEN`, `UNDER`, `CLEAR`. A texture `tachyon:drawn;<mod>:<name>;<kind>` (API 0.4.247) is
    /// drawn by the function `picture` in `assets/<mod>/shaders/picture/<name>.wgsl`; the frames are
    /// then those of the strip shown where none can be.
    pub fn moving_picture(
        &mut self,
        middle: [f32; 3],
        size: [f32; 2],
        color: u32,
        flags: u32,
        frames: Frames,
        texture: &str,
    ) {
        self.moving_picture_from(0, middle, size, color, flags, frames, texture);
    }

    /// [`Drawing::moving_picture`] that shows another frame than the first at tick 0 (API 0.4.232), any
    /// number modulo the count: things side by side with the same frames, each at its own. A function
    /// (`tachyon:drawn;…`) gets any number up to 255, however many frames its strip has (API 0.4.251).
    #[allow(clippy::too_many_arguments)]
    pub fn moving_picture_from(
        &mut self,
        first: u32,
        middle: [f32; 3],
        size: [f32; 2],
        color: u32,
        flags: u32,
        frames: Frames,
        texture: &str,
    ) {
        self.op(13, &[&middle[..], &size].concat());
        let count = match texture.starts_with("tachyon:drawn;") {
            true => frames.count.max(256),
            false => frames.count.max(1),
        };
        let first = first % count;
        self.ops.extend([color, flags, frames.count | first << 16]);
        self.ops
            .extend([frames.ticks, frames.spin].map(f32::to_bits));
        self.string(texture);
    }

    /// The flame of an engine (API 0.4.244). It is added to what is behind it and moves in every frame by itself.
    pub fn jet(&mut self, jet: &Jet) {
        self.op(22, &[jet.at, jet.way].concat());
        self.ops.push(jet.shape as u32);
        let numbers = [jet.power, jet.length, jet.radius];
        self.ops.extend(numbers.map(f32::to_bits));
        self.ops.push(jet.color);
    }

    /// What an engine left behind on its way (API 0.4.244): a glowing ribbon through points, the oldest first, that
    /// faces the camera. Of more than 64 the newest show, fewer than two are nothing. With [`Drawing::glide`]
    /// called every tick the points drift in every frame.
    pub fn wake(&mut self, look: WakeLook, points: &[WakePoint]) {
        let points = &points[points.len().saturating_sub(MOST_WAKE)..];
        if points.len() < 2 {
            return;
        }
        self.op(23, &[look.radius]);
        let words = [
            look.color,
            look.core.to_bits(),
            look.core_color,
            look.life.to_bits(),
            points.len() as u32,
        ];
        self.ops.extend(words);
        for point in points {
            let numbers = [point.at, point.carried, point.way].concat();
            self.ops.extend(numbers.into_iter().map(f32::to_bits));
            let numbers = [point.step, point.keeps, point.age];
            self.ops.extend(numbers.map(f32::to_bits));
        }
    }

    /// Puts the drawing on one of the mod's 64 layers in place of what was there; an empty one
    /// clears it. `origin` is where the positions count from.
    pub fn show(&self, layer: u32, dimension: &str, origin: Vec3) -> Result<(), String> {
        scene::draw(layer, dimension, origin, &self.ops, &self.text)
    }

    /// Like [`Drawing::show`], but the layer goes over from what it shows to this drawing in so many
    /// ticks (API 0.4.232), 1 to 20: with 1, called every tick, what moves in it moves in every frame and
    /// not twenty times a second. For that both drawings need the same operations in the same order;
    /// otherwise this one shows at once. Where things come and go, give each of them its
    /// [`Drawing::part`]: then that counts for each part alone.
    pub fn glide(
        &self,
        layer: u32,
        dimension: &str,
        origin: Vec3,
        ticks: u32,
    ) -> Result<(), String> {
        scene::glide(layer, dimension, origin, &self.ops, &self.text, ticks)
    }
}

/// The parts of a ribbon that fit in one operation; each begins with the last point of the one before.
fn pieces<T>(points: &[T]) -> impl Iterator<Item = &[T]> {
    let mut rest = points;
    std::iter::from_fn(move || {
        let piece = rest
            .get(..rest.len().min(MOST_POINTS))
            .filter(|p| p.len() >= 2)?;
        rest = &rest[piece.len() - 1..];
        Some(piece)
    })
}

/// A stack as the operations 7 and 10 name it: the id and right after it the components.
fn described(stack: &ItemStack) -> String {
    match stack.components.as_str() {
        "" | "{}" => stack.item.clone(),
        components => format!("{}{components}", stack.item),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_is_its_id_and_its_components() {
        let stack = |components: &str| ItemStack {
            item: "a:wand".into(),
            count: 2,
            components: components.into(),
        };
        let mut drawing = Drawing::new();
        drawing.stack([0.0; 3], 1.0, 0.0, 0, &stack(""));
        let plane = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        drawing.flat_stack([0.0; 3], plane, 1.0, 0, &stack("{\"a:rod\":1}"));
        assert_eq!(drawing.text, "a:wanda:wand{\"a:rod\":1}");
        assert_eq!(drawing.ops[..3], [7, 0, 0]);
        assert_eq!(drawing.ops[drawing.ops.len() - 2..], [6, 17]);
    }

    #[test]
    fn a_home_is_six_words_after_its_part() {
        let mut drawing = Drawing::new();
        drawing.part(1);
        drawing.home([2.0e7, 0.5, -1.0]);
        assert_eq!((drawing.ops[0], drawing.ops[3]), (18, 20));
        let word = |n: usize| u64::from(drawing.ops[4 + n]);
        let number = |n: usize| f64::from_bits(word(2 * n) | word(2 * n + 1) << 32);
        assert_eq!([0, 1, 2].map(number), [2.0e7, 0.5, -1.0]);
        assert_eq!(drawing.ops.len(), 10);
    }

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
    fn engines_have_flames_and_trails() {
        let mut drawing = Drawing::new();
        drawing.jet(&Jet {
            at: [0.0; 3],
            way: [0.0, 0.0, 1.0],
            shape: JetShape::Sheath,
            power: 1.0,
            length: 2.0,
            radius: 0.5,
            color: 7,
        });
        let [half, one, two] = [0.5f32, 1.0, 2.0].map(f32::to_bits);
        assert_eq!(drawing.ops, [22, 0, 0, 0, 0, 0, one, 2, one, two, half, 7]);
        let look = WakeLook {
            radius: 0.5,
            color: 8,
            core: 0.0,
            core_color: 9,
            life: 1.0,
        };
        let point = WakePoint {
            at: [0.0; 3],
            carried: [0.0; 3],
            way: [1.0, 0.0, 0.0],
            step: 0.5,
            keeps: 1.0,
            age: 2.0,
        };
        drawing = Drawing::new();
        drawing.wake(look, &[point]);
        assert!(drawing.is_empty());
        drawing.wake(look, &[point; 80]);
        assert_eq!(drawing.ops[..7], [23, half, 8, 0, 9, one, 64]);
        assert_eq!(drawing.ops.len(), 7 + 64 * 12);
        assert_eq!(drawing.ops[13..19], [one, 0, 0, half, one, two]);
    }

    #[test]
    fn a_text_is_kept_once() {
        let mut drawing = Drawing::new();
        for texture in ["a:b", "a:cd", "a:b", "", "a:c"] {
            drawing.quad([[0.0; 3]; 4], 7, 0, texture);
        }
        assert_eq!(drawing.text, "a:ba:cd");
        let one = drawing.ops.len() / 5;
        let texts = drawing.ops.chunks(one).map(|op| [op[one - 2], op[one - 1]]);
        let texts: Vec<[u32; 2]> = texts.collect();
        assert_eq!(texts, [[0, 3], [3, 4], [0, 3], [0, 0], [3, 3]]);
    }

    #[test]
    fn parts_begin_with_what_is_drawn_in_them() {
        let mut drawing = Drawing::new();
        drawing.part("nothing");
        assert!(drawing.is_empty());
        drawing.part([1, 2]);
        drawing.follow(Hook::At([0.0; 3]));
        let one = drawing.ops.clone();
        assert_eq!((one[0], one[3], one.len()), (18, 12, 10));
        drawing.part([1, 3]);
        drawing.follow(Hook::At([0.0; 3]));
        drawing.follow(Hook::At([0.0; 3]));
        assert_ne!(drawing.ops[11..13], one[1..3]);
        assert_eq!(drawing.ops[20], 12, "in the same part");
    }

    #[test]
    fn beams_have_two_ends() {
        let mut drawing = Drawing::new();
        let look = BeamLook {
            width: 0.5,
            length: 0.0,
            speed: 0.0,
            color: 7,
            flags: flags::GLOWS,
            texture: "a:b",
        };
        drawing.beam(Hook::Hand("id", [0.0; 3]), Hook::At([1.0, 0.0, 0.0]), look);
        let (one, half) = (1f32.to_bits(), 0.5f32.to_bits());
        let hand = [3, 0, 2, 0, 0, 0];
        // No entity: an empty text, which is anywhere.
        let place = [0, 0, 0, one, 0, 0];
        let rest = [half, 0, 0, 7, 16, 2, 3];
        assert_eq!(drawing.ops, [&[11][..], &hand, &place, &rest].concat());
        assert_eq!(drawing.text, "ida:b");
    }

    #[test]
    fn textures_lie_behind_quads() {
        let mut drawing = Drawing::new();
        let tiles = Tiles {
            depth: 16.0,
            across: [0.5, 0.0, 0.0],
            along: [0.0, 0.0, 0.25],
            start: [0.125, 1.0],
            run: [0.0, 2.0],
            texture: "a:b",
        };
        drawing.tiled([[0.0; 3]; 4], tiles, 7, flags::GLOWS);
        let lies = [16.0f32, 0.5, 0.0, 0.0, 0.0, 0.0, 0.25, 0.125, 1.0, 0.0, 2.0];
        let lies = lies.map(f32::to_bits);
        assert_eq!(
            drawing.ops,
            [&[15][..], &[0; 12], &lies, &[7, 16, 0, 3]].concat()
        );
        assert_eq!(drawing.text, "a:b");
    }

    #[test]
    fn strips_go_through_points() {
        let mut drawing = Drawing::new();
        let point = |x: f32| StripPoint {
            sides: [[x, 1.0, 0.0], [x, 0.0, 0.0]],
            along: x,
            color: 7,
            ..StripPoint::default()
        };
        drawing.strip(&[point(0.0), point(1.0)], flags::GLOWS, "a:b");
        let one = 1f32.to_bits();
        let points = [
            [0, one, 0, 0, 0, 0, 0, 0, one, 7],
            [one, one, 0, one, 0, 0, one, 0, one, 7],
        ];
        assert_eq!(
            drawing.ops,
            [&[16, 2][..], &points.concat(), &[16, 0, 3]].concat()
        );
        drawing = Drawing::new();
        drawing.strip(&[point(0.0)], 0, "");
        assert!(drawing.is_empty());
        // Between two ends: they come first, and every point has its part of the way.
        let ends = [Hook::At([0.0; 3]), Hook::Sight("id", [0.0, 0.0, 1.0])];
        drawing.strip_between(ends, &[(0.0, point(0.0)), (1.0, point(1.0))], 0, "a:b");
        let ends = [0, 0, 0, 0, 0, 0, 6, 0, 2, 0, 0, one];
        let points = points.map(|p| [&[p[6]][..], &p].concat());
        assert_eq!(
            drawing.ops,
            [&[17][..], &ends, &[2], &points.concat(), &[0, 2, 3]].concat()
        );
        assert_eq!(drawing.text, "ida:b");
        drawing = Drawing::new();
        // A longer one goes on from the last point of the piece before.
        let long: Vec<StripPoint> = (0..1025).map(|x| point(x as f32)).collect();
        drawing.strip(&long, 0, "");
        let second = 2 + 1024 * 10 + 3;
        assert_eq!(drawing.ops[second..second + 2], [16, 2]);
        assert_eq!(drawing.ops[second + 2], 1023f32.to_bits());
    }

    #[test]
    fn frames_may_begin_with_any() {
        let frames = Frames {
            count: 32,
            ticks: 0.5,
            spin: 0.0,
        };
        let numbers = |first: Option<u32>| {
            let mut drawing = Drawing::new();
            match first {
                Some(n) => {
                    drawing.moving_picture_from(n, [0.0; 3], [1.0; 2], 7, 0, frames, "a:b");
                }
                None => drawing.moving_picture([0.0; 3], [1.0; 2], 7, 0, frames, "a:b"),
            }
            drawing.ops[8]
        };
        assert_eq!((numbers(None), numbers(Some(0))), (32, 32));
        assert_eq!(numbers(Some(31)), 31 << 16 | 32);
        // Any number will do, such as the x of a block.
        assert_eq!(numbers(Some(65)), 1 << 16 | 32);
    }

    #[test]
    fn drawings_lie_on_items() {
        let mut drawing = Drawing::new();
        drawing.on_item("id", true, "a:b");
        assert_eq!(drawing.ops, [14, 0, 2, 1, 2, 3]);
        assert_eq!(drawing.text, "ida:b");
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
