//! The slots of menus as [`Slots`](crate::Slots) gets them, and its answers.

use crate::api::menus::ClickKind;
use crate::events::{SlotAnswer, SlotClick};

/// A slot on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSlot {
    /// Its place in the menu, as clicks name it.
    pub index: u32,
    pub x: i32,
    pub y: i32,
    /// 0 without a stack; slots with equal items have equal numbers, for this call.
    pub stack: u32,
    pub count: u32,
    /// The most items it holds of those in it, or of those under the mouse when it is empty.
    pub most: u32,
    /// As in `slot-handler.on-slot`, for tests of mods that make slots up.
    pub flags: u32,
}

impl MenuSlot {
    /// Reads the numbers of `slot-handler.on-slot`.
    pub fn read(numbers: &[u32]) -> Vec<Self> {
        let slots = numbers.chunks_exact(7);
        slots
            .map(|n| Self {
                index: n[0],
                x: n[1] as i32,
                y: n[2] as i32,
                stack: n[3],
                count: n[4],
                most: n[5],
                flags: n[6],
            })
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.stack == 0
    }

    /// How many more items fit.
    pub fn room(&self) -> u32 {
        self.most.saturating_sub(self.count)
    }

    /// It is one of the player's inventory.
    pub fn is_players(&self) -> bool {
        self.flags & 1 != 0
    }

    /// It shows what the menu makes.
    pub fn is_result(&self) -> bool {
        self.flags & 2 != 0
    }

    pub fn takes_carried(&self) -> bool {
        self.flags & 4 != 0
    }

    /// It takes the stack under the mouse.
    pub fn takes_pointed(&self) -> bool {
        self.flags & 8 != 0
    }

    /// The player may take what is in it.
    pub fn gives(&self) -> bool {
        self.flags & 16 != 0
    }

    /// A click with either button swaps the carried stack for the one in it.
    pub fn swaps(&self) -> bool {
        self.flags & 32 != 0
    }
}

impl SlotClick {
    fn new(slot: u32, button: u32, kind: ClickKind) -> Self {
        Self { slot, button, kind }
    }

    /// Takes or puts all.
    pub fn left(slot: u32) -> Self {
        Self::new(slot, 0, ClickKind::Pickup)
    }

    /// Takes half or puts one.
    pub fn right(slot: u32) -> Self {
        Self::new(slot, 1, ClickKind::Pickup)
    }

    /// A click with Shift.
    pub fn quick_move(slot: u32) -> Self {
        Self::new(slot, 0, ClickKind::QuickMove)
    }
}

impl SlotAnswer {
    /// Leaves the gesture to the next mod and the game.
    pub fn pass() -> Self {
        Self::clicks(Vec::new())
    }

    /// Clicks, and the game does what it does besides.
    pub fn clicks(clicks: Vec<SlotClick>) -> Self {
        Self {
            taken: false,
            clicks,
            more: false,
        }
    }

    /// Clicks in place of what the game would do.
    pub fn take(clicks: Vec<SlotClick>) -> Self {
        Self {
            taken: true,
            ..Self::clicks(clicks)
        }
    }

    /// Wants to see what came of the clicks (`Gesture::More`).
    pub fn and_more(mut self) -> Self {
        self.more = true;
        self
    }
}
