//! Small things about positions and stacks.

use crate::api::types::{BlockPos, ItemStack, Vec3};

impl BlockPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// The block `dx`, `dy`, `dz` further.
    pub fn offset(self, dx: i32, dy: i32, dz: i32) -> Self {
        Self::new(self.x + dx, self.y + dy, self.z + dz)
    }

    /// The lower corner of the block.
    pub fn corner(self) -> Vec3 {
        Vec3::new(self.x.into(), self.y.into(), self.z.into())
    }

    /// Steps along the axes from one block to the other.
    pub fn steps_to(self, to: Self) -> u32 {
        self.x.abs_diff(to.x) + self.y.abs_diff(to.y) + self.z.abs_diff(to.z)
    }
}

impl PartialEq for BlockPos {
    fn eq(&self, other: &Self) -> bool {
        (self.x, self.y, self.z) == (other.x, other.y, other.z)
    }
}

impl Eq for BlockPos {}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// The block the position is in.
    pub fn block(self) -> BlockPos {
        let [x, y, z] = [self.x, self.y, self.z].map(|v| v.floor() as i32);
        BlockPos::new(x, y, z)
    }

    pub fn distance(self, to: Self) -> f64 {
        let (x, y, z) = (self.x - to.x, self.y - to.y, self.z - to.z);
        (x * x + y * y + z * z).sqrt()
    }
}

/// The same item with the same components, and as many of them (API 0.4.231).
impl PartialEq for ItemStack {
    fn eq(&self, other: &Self) -> bool {
        self.same_item(other) && self.count == other.count
    }
}

impl ItemStack {
    pub fn new(item: &str, count: u32) -> Self {
        Self {
            item: item.to_owned(),
            count,
            components: String::new(),
        }
    }

    /// An empty slot.
    pub fn empty() -> Self {
        Self::new("minecraft:air", 0)
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0 || self.item == "minecraft:air"
    }

    /// The same items, more or fewer of them; an empty slot when none are left.
    pub fn with_count(&self, count: u32) -> Self {
        match count {
            0 => Self::empty(),
            _ => Self {
                count,
                ..self.clone()
            },
        }
    }

    /// Whether both are the same item with the same components, whatever their counts.
    pub fn same_item(&self, other: &Self) -> bool {
        self.item == other.item && self.components == other.components
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_and_stacks() {
        let at = Vec3::new(-0.5, 64.0, 2.9).block();
        assert!(at == BlockPos::new(-1, 64, 2));
        assert_eq!(at.steps_to(at.offset(1, -2, 0)), 3);
        assert_eq!(at.corner().distance(at.offset(3, 4, 0).corner()), 5.0);
        let coal = ItemStack::new("minecraft:coal", 3);
        assert!(coal.with_count(0).is_empty() && coal.same_item(&coal.with_count(9)));
    }
}
