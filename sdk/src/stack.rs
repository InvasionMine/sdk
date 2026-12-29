//! What the engine reads in the `minecraft:custom_data` of a stack (API 0.4.179): keys of its own
//! there, which set for one stack what `mod.toml` sets for every stack of an item. They go with
//! the stack from hand to hand and into the world's files, and tachyon's clients see them, as
//! they see the rest of the stack.
//!
//! ```
//! use tachyon_sdk::stack::{self, BAR_WIDTH, USE_HOLD};
//!
//! let held = stack::set_own("", USE_HOLD, Some("20".into())).unwrap();
//! assert_eq!(held, r#"{"minecraft:custom_data":{tachyon_use_hold:20}}"#);
//! let barred = stack::set_own(&held, BAR_WIDTH, Some("7".into())).unwrap();
//! assert_eq!(stack::own(&barred, BAR_WIDTH).as_deref(), Some("7"));
//! let back = stack::set_own(&barred, USE_HOLD, None).unwrap();
//! assert_eq!(back, r#"{"minecraft:custom_data":{tachyon_bar_width:7}}"#);
//! ```

use crate::snbt::Compound;

/// The component the keys are in.
pub const CUSTOM_DATA: &str = "minecraft:custom_data";

/// The charge of a stack of an item with `[items.charge]`; without it the stack has `start`. An int,
/// or a long above 2147483647 (API 0.4.229: `tachyon_charge:5000000000L`), up to 2^53.
pub const CHARGE: &str = "tachyon_charge";
/// The most charge this stack has, in place of `max` of `[items.charge]` (0.4.16); without that table
/// it gives a charge to this one stack, a vanilla armour with a jetpack built in (API 0.4.226).
/// An int or a long, as `CHARGE`.
pub const CHARGE_MAX: &str = "tachyon_charge_max";
/// The id of the fluid in a stack of an item with `[items.fluid]`, as a string (0.4.50).
pub const FLUID: &str = "tachyon_fluid";
/// How much of it, in millibuckets.
pub const FLUID_AMOUNT: &str = "tachyon_fluid_amount";
/// The most fluid this stack holds, in place of `capacity` of `[items.fluid]`; 0 holds none
/// (API 0.4.179).
pub const FLUID_CAPACITY: &str = "tachyon_fluid_capacity";
/// The data of a fluid with data that lies in the stack: a compound, as `networks::data_of` gives it
/// (API 0.4.180; the name since API 0.4.194).
pub const FLUID_DATA: &str = "tachyon_fluid_data";
/// How many of the slots of `[items.inventory]` this stack has, the first ones (API 0.4.179): the
/// others are not shown, and nothing goes into them. Without it, all.
pub const SLOTS: &str = "tachyon_slots";
/// Ticks this stack is held in use, in place of `hold` of `[items.use]`; 0 holds it not at all
/// (API 0.4.179). An item without `[items.use]` is held too when its stack has it.
pub const USE_HOLD: &str = "tachyon_use_hold";
/// How the arm holds this stack in use, as `animation` of `[items.use]`, a string (API 0.4.179).
pub const USE_ANIMATION: &str = "tachyon_use_animation";
/// Ticks between two calls of `held` for this stack, as `tick` of `[items.use]` (API 0.4.179).
pub const USE_TICK: &str = "tachyon_use_tick";
/// The length of the durability bar of this stack, 0 to 13 pixels, drawn in place of the one of
/// its damage, and also when it has none (API 0.4.179). The game's clients draw the one of the
/// damage. In the `custom_data` among the `components` of the item it is the bar of the stacks
/// without data of their own (API 0.4.226), and with [`BAR_STAYS`] beside it of all that do not have the
/// key; so is [`BAR_COLOR`].
pub const BAR_WIDTH: &str = "tachyon_bar_width";
/// The colour of that bar, `0xrrggbb`; green without it.
pub const BAR_COLOR: &str = "tachyon_bar_color";
/// Beside the two in the `custom_data` among the `components` of the item, not 0: other data of a stack
/// does not take the bar of its item away, and a stack changes each of the two keys by itself (API 0.4.229).
pub const BAR_STAYS: &str = "tachyon_bar_stays";
/// API 0.4.244: the key of the `custom_data` under which the stack keeps another one, `{id, count}`, as `keep_slots` of a
/// machine writes it: the bar is as long as that one is many, 64 for the whole of it, and is not there without one.
pub const BAR_OF: &str = "tachyon_bar_of";
/// API 0.4.191: the id of a head or skull item (`minecraft:zombie_head`, a head of a mod) that this
/// stack shows over the layers of its armour when worn on the head, as Tinkers' Construct's
/// slimeskull wears the head of its mob. The game's clients show the armour alone.
pub const WORN_HEAD: &str = "tachyon_worn_head";
/// API 0.4.191: the colour (`0xrrggbb`, an int) the head of [`WORN_HEAD`] is multiplied by, as the
/// slimeskull colours its mob's head as the material of its embellishment; without it the head
/// keeps its own colours.
pub const WORN_HEAD_COLOR: &str = "tachyon_worn_head_color";
/// API 0.4.260: a stack, `{id, components}`, that is seen worn over this one, as its own `[items.worn]` or armour says: ear
/// defenders in a helmet, a backpack on a chestplate. The game's clients show this one alone.
pub const WORN_OVER: &str = "tachyon_worn_over";
/// API 0.4.194: not 0: who wears this stack on the feet walks on powder snow, as in leather boots
/// (`canWalkOnPowderedSnow` of Forge). The game's clients sink on their own screen.
pub const SNOW_WALK: &str = "tachyon_snow_walk";
/// API 0.4.194: not 0: lying in the world, the stack takes no harm of fire, explosions and the rest (but
/// the void) and does not vanish with time, as the indestructible things of Forge mods.
pub const INDESTRUCTIBLE: &str = "tachyon_indestructible";
/// API 0.4.194: not 0: the stack stays with the player who dies with it, in its slot, as soulbound things
/// of mods do; without it, and without `living.keep-slots-on-death`, it falls like any other.
/// In the default components of an item it goes for all its stacks (API 0.4.229).
pub const KEEP_ON_DEATH: &str = "tachyon_keep_on_death";
/// API 0.4.229: three numbers `[x, y, z]`, each 0 to 16: the sweep of a sword with this stack reaches
/// those in the box of the one struck grown by so much to each side along each axis, in place of the
/// game's 1, 0.25 and 1, as the swords of ProjectE widen theirs with their charge. Anything else there
/// leaves the game's box. In the default components of an item it goes for all its stacks but those with
/// a word of their own.
pub const SWEEP: &str = "tachyon_sweep";
/// API 0.4.260: not 0: the stack is called by the potion in its `minecraft:potion_contents`: the name of its item,
/// `"Bucket of %1$s"`, has the potion's own for `%1$s`, "Potion of Healing". In the default components of an item
/// it goes for all its stacks but those with a word of their own. The game's clients show the `%1$s`.
pub const POTION_NAME: &str = "tachyon_potion_name";
/// API 0.4.235: 2 to 16 colours `0xrrggbb`, a list of numbers or an int array, that run along the letters of the
/// stack's name in the tooltip and above the hotbar, in place of the colour of its rarity or
/// `item_name`: each fades into the next and the last into the first. In the default components of an item it goes
/// for all its stacks but those with a list of their own. The game's clients show the plain colour.
pub const NAME_SHEEN: &str = "tachyon_name_sheen";

/// The text of the value under a key of the `custom_data` in the components of a stack, as
/// `item-stack.components` has them.
pub fn own(components: &str, key: &str) -> Option<String> {
    let all = Compound::read(components)?;
    let data = Compound::read(all.get(CUSTOM_DATA)?)?;
    data.get(key).map(str::to_owned)
}

/// The components of a stack with a key of their `custom_data` set to the text of a value, or
/// taken away with `None`; `None` for components that are no SNBT compound.
pub fn set_own(components: &str, key: &str, value: Option<String>) -> Option<String> {
    let text = match components.trim().is_empty() {
        true => "{}",
        false => components,
    };
    let mut all = Compound::read(text)?;
    let inner = all.get(CUSTOM_DATA).unwrap_or("{}").to_owned();
    let mut data = Compound::read(&inner)?;
    data.put(key, value);
    let data = (!data.is_empty()).then(|| data.to_string());
    all.put(CUSTOM_DATA, data);
    Some(all.components())
}
