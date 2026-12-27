//! Shorter ways to write what `api::look_parts` takes.

use crate::api::look_parts::{
    BuiltPiece, Change, Edit, Joint, ModelPart, MotionStep, PartLight, Path, PathPoint, PathTurn,
    Pose, PoseChange, Ride, Stance, TextPart, ThingPart,
};
use crate::api::moving::Turn;
use crate::api::sheets::{Mark, Sheet, Writing};
use crate::api::types::{BlockPos, ItemStack, Vec3};

const fn vec3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3 { x, y, z }
}

impl Pose {
    /// Where the part is by itself.
    pub const STILL: Self = Self {
        at: vec3(0.0, 0.0, 0.0),
        rotation: Turn::NONE,
        scale: vec3(1.0, 1.0, 1.0),
    };

    /// Moved so many blocks and turned about the middle of its block.
    pub const fn new(at: Vec3, rotation: Turn) -> Self {
        Self {
            at,
            rotation,
            ..Self::STILL
        }
    }
}

impl From<Pose> for MotionStep {
    /// Without its size.
    fn from(pose: Pose) -> Self {
        Self {
            at: pose.at,
            rotation: pose.rotation,
        }
    }
}

impl ModelPart {
    /// A model as it is, lit as the block and those beside it.
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            spin: None,
            scroll: None,
            color: 0xffff_ffff,
            light: PartLight::Around,
            shade: true,
            distance: 0,
            sight: None,
        }
    }
}

impl BuiltPiece {
    /// A model as it is with its corner there, counted from the block of the part, and lit as the block that corner
    /// is in.
    pub fn new(model: impl Into<String>, at: Vec3) -> Self {
        let block = |v: f64| v.floor() as i32;
        Self {
            model: model.into(),
            at,
            rotation: Turn::NONE,
            scale: vec3(1.0, 1.0, 1.0),
            light: BlockPos::new(block(at.x), block(at.y), block(at.z)),
            south: None,
        }
    }
}

impl ThingPart {
    /// A stack as belts show it, without a shadow.
    pub fn new(stack: ItemStack) -> Self {
        Self {
            stack,
            stance: Stance::Lies,
            angle: 0.0,
            offset: vec3(0.0, 0.0, 0.0),
            scale: 0.5,
            seed: 0,
            copies: None,
            near: 0,
            shadow: false,
            light: PartLight::Block,
            distance: 0,
            spin: None,
            glows: None,
            shade: true,
        }
    }
}

impl Joint {
    /// One that stands so far from the one before it.
    pub const fn at(at: Vec3) -> Self {
        Self {
            at,
            axis: vec3(0.0, 1.0, 0.0),
            begins: 0.0,
            ends: 0.0,
        }
    }

    pub const fn new(at: Vec3, axis: Vec3, begins: f32, ends: f32) -> Self {
        Self {
            at,
            axis,
            begins,
            ends,
        }
    }
}

impl TextPart {
    /// A text component in JSON, white, in the middle, as large as the names of players.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            scale: 0.025,
            align: 0.5,
            color: 0xffff_ffff,
            shadow: false,
            cell: None,
            width: None,
            outline: None,
            light: PartLight::Around,
            distance: 0,
        }
    }
}

impl Writing {
    /// A text component in JSON with its upper left corner there, a pixel of the sheet to one of the font;
    /// `0xrrggbbaa` for letters without a colour of their own.
    pub fn new(text: impl Into<String>, x: f32, y: f32, color: u32) -> Self {
        Self {
            text: text.into(),
            x,
            y,
            z: 0.0,
            wide: 1.0,
            high: 1.0,
            color,
            bright: false,
            window: None,
            runs: None,
        }
    }
}

impl Sheet {
    /// With 16 pixels to a block, its point (0, 0) at the middle of its block.
    pub fn new(marks: Vec<Mark>) -> Self {
        Self {
            marks,
            scale: 0.0625,
            pose: Pose::STILL,
            light: PartLight::Around,
            distance: 0,
        }
    }
}

impl Path {
    /// A path through points, as far along as the way through them is long.
    pub fn through(points: impl IntoIterator<Item = Vec3>, turn: PathTurn) -> Self {
        let mut along = 0.0;
        let mut before: Option<Vec3> = None;
        let points = points.into_iter().map(|at| {
            if let Some(from) = before {
                let (x, y, z) = (at.x - from.x, at.y - from.y, at.z - from.z);
                along += (x * x + y * y + z * z).sqrt();
            }
            before = Some(at);
            PathPoint {
                at,
                along: along as f32,
            }
        });
        Self {
            points: points.collect(),
            turn,
            lift: 0.0,
        }
    }
}

impl Edit {
    /// A thing on a path.
    pub fn ride(block: BlockPos, name: impl Into<String>, number: u32, ride: Ride) -> Self {
        Self::new(block, name, number, Change::Ride(Some(ride)))
    }

    pub fn new(block: BlockPos, name: impl Into<String>, number: u32, change: Change) -> Self {
        Self {
            block,
            name: name.into(),
            number,
            change,
        }
    }

    /// So many revolutions a minute from now on.
    pub fn speed(block: BlockPos, name: impl Into<String>, number: u32, speed: f32) -> Self {
        Self::new(block, name, number, Change::Speed(speed))
    }

    /// A pose that shows in so many ticks.
    pub fn pose(
        block: BlockPos,
        name: impl Into<String>,
        number: u32,
        pose: Pose,
        ticks: u32,
    ) -> Self {
        let change = Change::Pose(PoseChange { pose, ticks });
        Self::new(block, name, number, change)
    }
}
