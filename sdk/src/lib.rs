//! SDK for tachyon mods in Rust.
//!
//! A mod is a type that implements [`Mod`]; [`run!`] makes the component of it:
//!
//! ```ignore
//! use tachyon_sdk::prelude::*;
//!
//! struct Greeter {
//!     greeting: String,
//! }
//!
//! impl Mod for Greeter {
//!     fn start(config: Config) -> Result<Self, String> {
//!         subscribe(&[EventKind::PlayerJoin]);
//!         Command::new("greet", "Greets a player")
//!             .then(argument("who", ArgumentKind::Player).runs())
//!             .register()?;
//!         Ok(Self { greeting: config.text("greeting", "Hello") })
//!     }
//!
//!     fn event(&mut self, event: Event) -> Outcome {
//!         if let Event::PlayerJoin(player) = event {
//!             game::send_message(&player.uuid, &self.greeting.as_str().into());
//!         }
//!         Outcome::Pass
//!     }
//!
//!     fn command(&mut self, call: Invocation) -> Result<i32, String> {
//!         let who = call.player_at("who").ok_or("nobody")?;
//!         game::send_message(&who.uuid, &self.greeting.as_str().into());
//!         Ok(1)
//!     }
//! }
//!
//! tachyon_sdk::run!(Greeter);
//! ```
//!
//! The handlers a mod needs besides ([`Machines`], [`Mobs`], [`Items`], [`Happenings`], [`Effects`], [`Gui`],
//! [`Settings`], [`Tooltips`], [`Slots`], [`Schematics`], [`Maps`], [`Input`]) are traits of the same type, named after it:
//! `tachyon_sdk::run!(Greeter, machines, tooltips);`. The interfaces of the API are the modules of
//! [`api`], one to one with the package in `wit/` and `docs/MOD_API.md`.

mod command;
mod config;
mod draw;
mod handlers;
mod look_parts;
mod moving;
mod place;
mod slots;
pub mod snbt;
pub mod stack;
mod text;

pub use command::{
    Command, Node, argument, identifier, item_or_tag, literal, long_argument, number_argument,
    snbt_argument,
};
pub use config::Config;
pub use draw::{
    BeamLook, Drawing, Frames, Hook, ItemShown, Jet, JetShape, StripPoint, Tiles, WakeLook,
    WakePoint, flags,
};
pub use exports::fuel::exports::tachyon::api::fuel_handler::BurningFuel;
pub use handlers::Fuels;
#[doc(hidden)]
pub use handlers::State;
pub use handlers::{
    Aims, Animations, Assembly, Attacks, Background, Biomes, BlockHits, Blocks, Blows, Bodies,
    BoneMeals, Books, Carries, Carvers, Chunks, ClickGuesses, Clicks, Column, Crafting,
    CraftingWindows, Cuts, DataReload, Dig, DigProgress, DigSpeed, Dispensers, EachFrame, Effects,
    EntityHits, EntityMenus, EventsNext, Expiry, Features, FluidOffers, FluidStores, Generators,
    Gui, Hands, Happenings, Harvests, Hurts, Impacts, Ingredients, Input, Inventories,
    ItemPredicates, Items, Keyboard, Launches, Layouts, Lightning, LightningSpawns, LivingBodies,
    Logins, Loot, Lootings, Lying, LyingTicks, MachineLife, MachineSettle, MachineWorld, Machines,
    Maps, MenuSlots, MenuText, Menus, Merchants, Mobs, Mod, Motion, Notes, OldData, OldEntities,
    OldItems, OwnUses, Picks, Pickups, Portals, Rails, ResourceReload, Schematics, Settings,
    ShotTicks, Shots, Sleep, Slots, SparedHits, Stacking, Stations, Steers, Steps, Structures,
    Suggestions, Teleports, Terminals, Tnt, TooltipThings, Tooltips, Touches, Transfers, Trees,
    UseOn, Web, WindowTicks,
};
pub use slots::MenuSlot;
pub use text::Styled;

/// The interfaces a mod calls.
pub mod api {
    wit_bindgen::generate!({
        path: "../wit",
        inline: "
            package tachyon:sdk;
            world calls {
                import tachyon:api/types@0.4.0;
                import tachyon:api/log@0.4.0;
                import tachyon:api/host@0.4.0;
                import tachyon:api/storage@0.4.0;
                import tachyon:api/scheduler@0.4.0;
                import tachyon:api/background@0.4.0;
                import tachyon:api/web@0.4.0;
                import tachyon:api/game@0.4.0;
                import tachyon:api/%world@0.4.0;
                import tachyon:api/entities@0.4.0;
                import tachyon:api/inventory@0.4.0;
                import tachyon:api/registries@0.4.0;
                import tachyon:api/commands@0.4.0;
                import tachyon:api/events@0.4.0;
                import tachyon:api/events-next@0.4.0;
                import tachyon:api/hud@0.4.0;
                import tachyon:api/mods@0.4.0;
                import tachyon:api/permissions@0.4.0;
                import tachyon:api/channel@0.4.0;
                import tachyon:api/keys@0.4.0;
                import tachyon:api/screens@0.4.0;
                import tachyon:api/machines@0.4.0;
                import tachyon:api/recipes@0.4.0;
                import tachyon:api/mobs@0.4.0;
                import tachyon:api/items@0.4.0;
                import tachyon:api/happenings@0.4.0;
                import tachyon:api/effects@0.4.0;
                import tachyon:api/lying@0.4.0;
                import tachyon:api/projectiles@0.4.0;
                import tachyon:api/riding@0.4.0;
                import tachyon:api/living@0.4.0;
                import tachyon:api/forms@0.4.0;
                import tachyon:api/carrying@0.4.0;
                import tachyon:api/moving@0.4.0;
                import tachyon:api/physics@0.4.0;
                import tachyon:api/look-parts@0.4.0;
                import tachyon:api/stages@0.4.0;
                import tachyon:api/skies@0.4.0;
                import tachyon:api/held-looks@0.4.0;
                import tachyon:api/held-models@0.4.0;
                import tachyon:api/lights@0.4.0;
                import tachyon:api/sheets@0.4.0;
                import tachyon:api/entity-menus@0.4.0;
                import tachyon:api/merchants@0.4.0;
                import tachyon:api/terminals@0.4.0;
                import tachyon:api/crafting-windows@0.4.0;
                import tachyon:api/settings@0.4.0;
                import tachyon:api/view@0.4.0;
                import tachyon:api/textures@0.4.0;
                import tachyon:api/text-grids@0.4.0;
                import tachyon:api/keyboard@0.4.0;
                import tachyon:api/sound-streams@0.4.0;
                import tachyon:api/scene@0.4.0;
                import tachyon:api/pulses@0.4.0;
                import tachyon:api/emitters@0.4.0;
                import tachyon:api/food@0.4.0;
                import tachyon:api/overlays@0.4.0;
                import tachyon:api/lenses@0.4.0;
                import tachyon:api/networks@0.4.0;
                import tachyon:api/catalog@0.4.0;
                import tachyon:api/gui@0.4.0;
                import tachyon:api/menus@0.4.0;
                import tachyon:api/files@0.4.0;
                import tachyon:api/pack-files@0.4.0;
                import tachyon:api/resource-files@0.4.0;
                import tachyon:api/schematics@0.4.0;
                import tachyon:api/builds@0.4.0;
                import tachyon:api/maps@0.4.0;
                import tachyon:api/logins@0.4.0;
                import tachyon:api/database@0.4.0;
            }
        ",
        world: "tachyon:sdk/calls",
        generate_all,
    });

    pub use tachyon::api::*;
}

/// What the engine calls: one world per handler, so that a mod exports only those it has. The
/// types are those of [`api`].
#[doc(hidden)]
pub mod exports {
    pub mod handler {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-handler; world handler { export tachyon:api/handler@0.4.0; }",
            world: "tachyon:sdk-handler/handler",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/events@0.4.0": crate::api::events,
                "tachyon:api/commands@0.4.0": crate::api::commands,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_handler",
        });
    }
    pub mod machines {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-machines; world machines { export tachyon:api/machine-handler@0.4.0; }",
            world: "tachyon:sdk-machines/machines",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_machines",
        });
    }
    pub mod mobs {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-mobs; world mobs { export tachyon:api/mob-handler@0.4.0; }",
            world: "tachyon:sdk-mobs/mobs",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/mobs@0.4.0": crate::api::mobs,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_mobs",
        });
    }
    pub mod items {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-items; world items { export tachyon:api/item-handler@0.4.0; }",
            world: "tachyon:sdk-items/items",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_items",
        });
    }
    pub mod events_next {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-events-next; world events-next { export tachyon:api/event-next-handler@0.4.0; }",
            world: "tachyon:sdk-events-next/events-next",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/events@0.4.0": crate::api::events,
                "tachyon:api/events-next@0.4.0": crate::api::events_next,
                "tachyon:api/view@0.4.0": crate::api::view,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_events_next",
        });
    }
    pub mod happenings {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-happenings; world happenings { export tachyon:api/happening-handler@0.4.0; }",
            world: "tachyon:sdk-happenings/happenings",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/events@0.4.0": crate::api::events,
                "tachyon:api/happenings@0.4.0": crate::api::happenings,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_happenings",
        });
    }
    pub mod effects {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-effects; world effects { export tachyon:api/effect-handler@0.4.0; }",
            world: "tachyon:sdk-effects/effects",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/effects@0.4.0": crate::api::effects,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_effects",
        });
    }
    pub mod gui {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-gui; world gui { export tachyon:api/gui-handler@0.4.0; }",
            world: "tachyon:sdk-gui/gui",
            with: { "tachyon:api/gui@0.4.0": crate::api::gui },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_gui",
        });
    }
    pub mod settings {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-settings; world settings { export tachyon:api/settings-handler@0.4.0; }",
            world: "tachyon:sdk-settings/settings",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_settings",
        });
    }
    pub mod tooltips {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-tooltips; world tooltips { export tachyon:api/tooltip-handler@0.4.0; }",
            world: "tachyon:sdk-tooltips/tooltips",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_tooltips",
        });
    }
    pub mod tooltip_things {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-tooltip-things; world rows { export tachyon:api/tooltip-things-handler@0.4.0; }",
            world: "tachyon:sdk-tooltip-things/rows",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/terminals@0.4.0": crate::api::terminals,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_tooltip_things",
        });
    }
    /// API 0.4.194.
    pub mod aims {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-aims; world aims { export tachyon:api/aim-handler@0.4.0; }",
            world: "tachyon:sdk-aims/aims",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_aims",
        });
    }
    /// API 0.4.229.
    pub mod attacks {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-attacks; world attacks { export tachyon:api/attack-handler@0.4.0; }",
            world: "tachyon:sdk-attacks/attacks",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_attacks",
        });
    }
    /// API 0.4.272.
    pub mod own_uses {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-own-uses; world own-uses { export tachyon:api/own-use-handler@0.4.0; }",
            world: "tachyon:sdk-own-uses/own-uses",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_own_uses",
        });
    }
    /// API 0.4.229.
    pub mod click_guesses {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-click-guesses; world guesses { export tachyon:api/click-guess-handler@0.4.0; }",
            world: "tachyon:sdk-click-guesses/guesses",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_click_guesses",
        });
    }
    /// API 0.4.269.
    pub mod steers {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-steers; world steers { export tachyon:api/steer-handler@0.4.0; }",
            world: "tachyon:sdk-steers/steers",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_steers",
        });
    }
    /// API 0.4.229.
    pub mod transfers {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-transfers; world transfers { export tachyon:api/transfer-handler@0.4.0; }",
            world: "tachyon:sdk-transfers/transfers",
            with: { "tachyon:api/menus@0.4.0": crate::api::menus },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_transfers",
        });
    }
    pub mod slots {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-slots; world slots { export tachyon:api/slot-handler@0.4.0; }",
            world: "tachyon:sdk-slots/slots",
            with: { "tachyon:api/menus@0.4.0": crate::api::menus },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_slots",
        });
    }
    pub mod schematics {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-schematics; world schematics { export tachyon:api/schematic-handler@0.4.0; }",
            world: "tachyon:sdk-schematics/schematics",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_schematics",
        });
    }
    pub mod maps {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-maps; world maps { export tachyon:api/map-handler@0.4.0; }",
            world: "tachyon:sdk-maps/maps",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_maps",
        });
    }
    /// API 0.4.190.
    pub mod books {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-books; world books { export tachyon:api/book-handler@0.4.0; }",
            world: "tachyon:sdk-books/books",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_books",
        });
    }
    /// API 0.4.185.
    pub mod animations {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-animations; world animations { export tachyon:api/animation-handler@0.4.0; }",
            world: "tachyon:sdk-animations/animations",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_animations",
        });
    }
    pub mod input {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-input; world input { export tachyon:api/input-handler@0.4.0; }",
            world: "tachyon:sdk-input/input",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_input",
        });
    }
    /// API 0.4.244.
    pub mod keyboards {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-keyboards; world keyboards { export tachyon:api/keyboard-handler@0.4.0; }",
            world: "tachyon:sdk-keyboards/keyboards",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_keyboards",
        });
    }
    pub mod logins {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-logins; world logins { export tachyon:api/login-handler@0.4.0; }",
            world: "tachyon:sdk-logins/logins",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_logins",
        });
    }
    pub mod structures {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-structures; world structures { export tachyon:api/structure-handler@0.4.0; }",
            world: "tachyon:sdk-structures/structures",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_structures",
        });
    }
    pub mod blocks {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-blocks; world blocks { export tachyon:api/block-handler@0.4.0; }",
            world: "tachyon:sdk-blocks/blocks",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_blocks",
        });
    }
    pub mod dig {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-dig; world dig { export tachyon:api/dig-handler@0.4.0; }",
            world: "tachyon:sdk-dig/dig",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_dig",
        });
    }
    pub mod dig_speed {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-dig-speed; world dig-speed { export tachyon:api/dig-speed-handler@0.4.0; }",
            world: "tachyon:sdk-dig-speed/dig-speed",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_dig_speed",
        });
    }
    pub mod motion {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-motion; world motion { export tachyon:api/motion-handler@0.4.0; }",
            world: "tachyon:sdk-motion/motion",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_motion",
        });
    }
    pub mod inventories {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-inventories; world inventories { export tachyon:api/inventory-handler@0.4.0; }",
            world: "tachyon:sdk-inventories/inventories",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_inventories",
        });
    }
    pub mod bone_meals {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-bone-meals; world bone-meals { export tachyon:api/bone-meal-handler@0.4.0; }",
            world: "tachyon:sdk-bone-meals/bone-meals",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_bone_meals",
        });
    }
    pub mod dispensers {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-dispensers; world dispensers { export tachyon:api/dispense-handler@0.4.0; }",
            world: "tachyon:sdk-dispensers/dispensers",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_dispensers",
        });
    }
    pub mod crafting {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-crafting; world crafting { export tachyon:api/crafting-handler@0.4.0; }",
            world: "tachyon:sdk-crafting/crafting",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_crafting",
        });
    }
    pub mod assembly {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-assembly; world assembly { export tachyon:api/assembly-handler@0.4.0; }",
            world: "tachyon:sdk-assembly/assembly",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_assembly",
        });
    }
    pub mod stations {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-stations; world stations { export tachyon:api/station-handler@0.4.0; }",
            world: "tachyon:sdk-stations/stations",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_stations",
        });
    }
    pub mod ingredients {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-ingredients; world ingredients { export tachyon:api/ingredient-handler@0.4.0; }",
            world: "tachyon:sdk-ingredients/ingredients",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_ingredients",
        });
    }
    pub mod item_predicates {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-item-predicates; world item-predicates { export tachyon:api/item-predicate-handler@0.4.0; }",
            world: "tachyon:sdk-item-predicates/item-predicates",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_item_predicates",
        });
    }
    pub mod background {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-background; world background-work { export tachyon:api/background-handler@0.4.0; }",
            world: "tachyon:sdk-background/background-work",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_background",
        });
    }
    pub mod block_hits {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-block-hits; world block-hits { export tachyon:api/block-hit-handler@0.4.0; }",
            world: "tachyon:sdk-block-hits/block-hits",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_block_hits",
        });
    }
    pub mod entity_hits {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-entity-hits; world entity-hits { export tachyon:api/entity-hit-handler@0.4.0; }",
            world: "tachyon:sdk-entity-hits/entity-hits",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_entity_hits",
        });
    }
    pub mod sleep {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-sleep; world sleep { export tachyon:api/sleep-handler@0.4.0; }",
            world: "tachyon:sdk-sleep/sleep",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_sleep",
        });
    }
    pub mod carries {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-carries; world carries { export tachyon:api/carry-handler@0.4.0; }",
            world: "tachyon:sdk-carries/carries",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/carrying@0.4.0": crate::api::carrying,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_carries",
        });
    }
    pub mod bodies {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-bodies; world bodies { export tachyon:api/body-handler@0.4.0; }",
            world: "tachyon:sdk-bodies/bodies",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/moving@0.4.0": crate::api::moving,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_bodies",
        });
    }
    pub mod physics {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-physics; world physics { export tachyon:api/physics-handler@0.4.0; }",
            world: "tachyon:sdk-physics/physics",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/moving@0.4.0": crate::api::moving,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_physics",
        });
    }
    pub mod notes {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-notes; world notes { export tachyon:api/note-handler@0.4.0; }",
            world: "tachyon:sdk-notes/notes",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_notes",
        });
    }
    pub mod use_on {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-use-on; world use-on-items { export tachyon:api/use-on-handler@0.4.0; }",
            world: "tachyon:sdk-use-on/use-on-items",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_use_on",
        });
    }
    pub mod crafting_windows {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-crafting-windows; world orders { export tachyon:api/crafting-window-handler@0.4.0; }",
            world: "tachyon:sdk-crafting-windows/orders",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
                "tachyon:api/terminals@0.4.0": crate::api::terminals,
                "tachyon:api/crafting-windows@0.4.0": crate::api::crafting_windows,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_crafting_windows",
        });
    }
    pub mod lying {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-lying; world things { export tachyon:api/lying-handler@0.4.0; }",
            world: "tachyon:sdk-lying/things",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/lying@0.4.0": crate::api::lying,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_lying",
        });
    }
    pub mod lying_ticks {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-lying-ticks; world ticks { export tachyon:api/lying-tick-handler@0.4.0; }",
            world: "tachyon:sdk-lying-ticks/ticks",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/lying@0.4.0": crate::api::lying,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_lying_ticks",
        });
    }
    pub mod window_ticks {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-window-ticks; world window-ticks { export tachyon:api/window-tick-handler@0.4.0; }",
            world: "tachyon:sdk-window-ticks/window-ticks",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_window_ticks",
        });
    }
    pub mod frames {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-frames; world frames { export tachyon:api/frame-handler@0.4.0; }",
            world: "tachyon:sdk-frames/frames",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_frames",
        });
    }
    pub mod expiry {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-expiry; world expiry { export tachyon:api/expiry-handler@0.4.0; }",
            world: "tachyon:sdk-expiry/expiry",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/lying@0.4.0": crate::api::lying,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_expiry",
        });
    }
    pub mod rails {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-rail; world rails { export tachyon:api/rail-handler@0.4.0; }",
            world: "tachyon:sdk-rail/rails",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_rails",
        });
    }
    pub mod fluid_offers {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-fluid-offer; world fluid-offers { export tachyon:api/fluid-offer-handler@0.4.0; }",
            world: "tachyon:sdk-fluid-offer/fluid-offers",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_fluid_offers",
        });
    }
    pub mod fluid_stores {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-fluid-store; world fluid-stores { export tachyon:api/fluid-store-handler@0.4.0; }",
            world: "tachyon:sdk-fluid-store/fluid-stores",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_fluid_stores",
        });
    }
    pub mod suggestions {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-suggestion; world suggestions { export tachyon:api/suggestion-handler@0.4.0; }",
            world: "tachyon:sdk-suggestion/suggestions",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_suggestions",
        });
    }
    pub mod touches {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-touch; world touches { export tachyon:api/touch-handler@0.4.0; }",
            world: "tachyon:sdk-touch/touches",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_touches",
        });
    }
    pub mod trees {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-trees; world trees { export tachyon:api/tree-handler@0.4.0; }",
            world: "tachyon:sdk-trees/trees",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/world@0.4.0": crate::api::world,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_trees",
        });
    }
    pub mod tnt {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-tnt; world tnt { export tachyon:api/tnt-handler@0.4.0; }",
            world: "tachyon:sdk-tnt/tnt",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_tnt",
        });
    }
    pub mod stacking {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-stacking; world stacks { export tachyon:api/stacking-handler@0.4.0; }",
            world: "tachyon:sdk-stacking/stacks",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_stacking",
        });
    }
    pub mod terminals {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-terminals; world lists { export tachyon:api/terminal-handler@0.4.0; }",
            world: "tachyon:sdk-terminals/lists",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_terminals",
        });
    }
    pub mod entity_menus {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-entity-menus; world carried { export tachyon:api/entity-menu-handler@0.4.0; }",
            world: "tachyon:sdk-entity-menus/carried",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_entity_menus",
        });
    }
    pub mod merchants {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-merchants; world trading { export tachyon:api/merchant-handler@0.4.0; }",
            world: "tachyon:sdk-merchants/trading",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_merchants",
        });
    }
    pub mod picks {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-picks; world picks { export tachyon:api/pick-handler@0.4.0; }",
            world: "tachyon:sdk-picks/picks",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_picks",
        });
    }
    pub mod damage {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-damage; world damage { export tachyon:api/damage-handler@0.4.0; }",
            world: "tachyon:sdk-damage/damage",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_damage",
        });
    }
    /// API 0.4.194.
    pub mod steps {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-steps; world steps { export tachyon:api/step-handler@0.4.0; }",
            world: "tachyon:sdk-steps/steps",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_steps",
        });
    }
    /// API 0.4.244.
    pub mod lightning {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-lightning; world lightning { export tachyon:api/lightning-handler@0.4.0; }",
            world: "tachyon:sdk-lightning/lightning",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_lightning",
        });
    }
    /// API 0.4.264.
    pub mod lightning_spawn {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-lightning-spawn; world lightning-spawn { export tachyon:api/lightning-spawn-handler@0.4.0; }",
            world: "tachyon:sdk-lightning-spawn/lightning-spawn",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_lightning_spawn",
        });
    }
    /// API 0.4.190.
    pub mod launch {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-launch; world launch { export tachyon:api/launch-handler@0.4.0; }",
            world: "tachyon:sdk-launch/launch",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_launch",
        });
    }
    /// API 0.4.229.
    pub mod shot_tick {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-shot-tick; world shot-tick { export tachyon:api/shot-tick-handler@0.4.0; }",
            world: "tachyon:sdk-shot-tick/shot-tick",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_shot_tick",
        });
    }
    /// Stack-dependent furnace fuel (API 0.4.272).
    pub mod fuel {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-fuel; world fuel { export tachyon:api/fuel-handler@0.4.0; }",
            world: "tachyon:sdk-fuel/fuel",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_fuel",
        });
    }
    /// API 0.4.194.
    pub mod click {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-click; world click { export tachyon:api/click-handler@0.4.0; }",
            world: "tachyon:sdk-click/click",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_click",
        });
    }
    /// API 0.4.194.
    pub mod looting {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-looting; world looting { export tachyon:api/looting-handler@0.4.0; }",
            world: "tachyon:sdk-looting/looting",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_looting",
        });
    }
    /// API 0.4.190.
    pub mod harvest {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-harvest; world harvest { export tachyon:api/harvest-handler@0.4.0; }",
            world: "tachyon:sdk-harvest/harvest",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_harvest",
        });
    }
    /// API 0.4.190.
    pub mod hurt {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-hurt; world hurt { export tachyon:api/hurt-handler@0.4.0; }",
            world: "tachyon:sdk-hurt/hurt",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_hurt",
        });
    }
    /// API 0.4.239.
    pub mod spared {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-spared; world spared { export tachyon:api/spared-handler@0.4.0; }",
            world: "tachyon:sdk-spared/spared",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_spared",
        });
    }
    pub mod impact {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-impact; world impact { export tachyon:api/impact-handler@0.4.0; }",
            world: "tachyon:sdk-impact/impact",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_impact",
        });
    }
    pub mod shot {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-shot; world shot { export tachyon:api/shot-handler@0.4.0; }",
            world: "tachyon:sdk-shot/shot",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_shot",
        });
    }
    pub mod teleport {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-teleport; world teleport { export tachyon:api/teleport-handler@0.4.0; }",
            world: "tachyon:sdk-teleport/teleport",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_teleport",
        });
    }
    pub mod portal {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-portal; world portal { export tachyon:api/portal-handler@0.4.0; }",
            world: "tachyon:sdk-portal/portal",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_portal",
        });
    }
    pub mod dig_progress {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-dig-progress; world dig-progress { export tachyon:api/dig-progress-handler@0.4.0; }",
            world: "tachyon:sdk-dig-progress/dig-progress",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_dig_progress",
        });
    }
    pub mod loot {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-loot; world loot { export tachyon:api/loot-handler@0.4.0; }",
            world: "tachyon:sdk-loot/loot",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_loot",
        });
    }
    pub mod pickup {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-pickup; world pickup { export tachyon:api/pickup-handler@0.4.0; }",
            world: "tachyon:sdk-pickup/pickup",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_pickup",
        });
    }
    pub mod chunks {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-chunks; world chunks { export tachyon:api/chunk-handler@0.4.0; }",
            world: "tachyon:sdk-chunks/chunks",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_chunks",
        });
    }
    pub mod hands {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-hands; world hands { export tachyon:api/hands-handler@0.4.0; }",
            world: "tachyon:sdk-hands/hands",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_hands",
        });
    }
    pub mod machine_life {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-machine-life; world machine-life { export tachyon:api/machine-life-handler@0.4.0; }",
            world: "tachyon:sdk-machine-life/machine-life",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_machine_life",
        });
    }
    pub mod machine_settle {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-machine-settle; world machine-settle { export tachyon:api/machine-settle-handler@0.4.0; }",
            world: "tachyon:sdk-machine-settle/machine-settle",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_machine_settle",
        });
    }
    pub mod machine_world {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-machine-world; world machine-world { export tachyon:api/machine-world-handler@0.4.0; }",
            world: "tachyon:sdk-machine-world/machine-world",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_machine_world",
        });
    }
    pub mod old_data {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-old-data; world old-data { export tachyon:api/old-data-handler@0.4.0; }",
            world: "tachyon:sdk-old-data/old-data",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_old_data",
        });
    }
    pub mod old_entities {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-old-entities; world old-entities { export tachyon:api/old-entity-handler@0.4.0; }",
            world: "tachyon:sdk-old-entities/old-entities",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_old_entities",
        });
    }
    pub mod menus {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-menus; world menus { export tachyon:api/menu-handler@0.4.0; }",
            world: "tachyon:sdk-menus/menus",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_menus",
        });
    }
    pub mod menu_slots {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-menu-slots; world menu-slots { export tachyon:api/menu-slot-handler@0.4.0; }",
            world: "tachyon:sdk-menu-slots/menu-slots",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_menu_slots",
        });
    }
    pub mod menu_text {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-menu-text; world menu-text { export tachyon:api/menu-text-handler@0.4.0; }",
            world: "tachyon:sdk-menu-text/menu-text",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/inventory@0.4.0": crate::api::inventory,
                "tachyon:api/machines@0.4.0": crate::api::machines,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_menu_text",
        });
    }
    pub mod data_reload {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-data-reload; world data-reload { export tachyon:api/data-reload-handler@0.4.0; }",
            world: "tachyon:sdk-data-reload/data-reload",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_data_reload",
        });
    }
    pub mod web {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-web; world web-news { export tachyon:api/web-handler@0.4.0; }",
            world: "tachyon:sdk-web/web-news",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_web",
        });
    }
    pub mod resource_reload {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-resource-reload; world resource-reload { export tachyon:api/resource-reload-handler@0.4.0; }",
            world: "tachyon:sdk-resource-reload/resource-reload",
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_resource_reload",
        });
    }
    pub mod generators {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-generators; world generators { export tachyon:api/generator-handler@0.4.0; }",
            world: "tachyon:sdk-generators/generators",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_generators",
        });
    }

    pub mod biomes {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-biomes; world biomes { export tachyon:api/biome-handler@0.4.0; }",
            world: "tachyon:sdk-biomes/biomes",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_biomes",
        });
    }

    pub mod carvers {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-carvers; world carvers { export tachyon:api/carver-handler@0.4.0; }",
            world: "tachyon:sdk-carvers/carvers",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_carvers",
        });
    }

    pub mod features {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-features; world features { export tachyon:api/feature-handler@0.4.0; }",
            world: "tachyon:sdk-features/features",
            with: {
                "tachyon:api/types@0.4.0": crate::api::types,
                "tachyon:api/world@0.4.0": crate::api::world,
            },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_features",
        });
    }
    pub mod layouts {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-layouts; world layouts { export tachyon:api/layout-handler@0.4.0; }",
            world: "tachyon:sdk-layouts/layouts",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_layouts",
        });
    }
    pub mod old_items {
        wit_bindgen::generate!({
            path: "../wit",
            inline: "package tachyon:sdk-old-items; world old-items { export tachyon:api/old-item-handler@0.4.0; }",
            world: "tachyon:sdk-old-items/old-items",
            with: { "tachyon:api/types@0.4.0": crate::api::types },
            generate_all,
            pub_export_macro: true,
            export_macro_name: "export_old_items",
        });
    }
}

/// What the handlers get beside the types of [`api`].
pub mod events {
    pub use crate::api::effects::{Moment as EffectMoment, Stage as EffectStage};
    pub use crate::api::events_next::{
        Event as EventNext, EventKind as EventKindNext, Outcome as OutcomeNext,
    };
    pub use crate::api::happenings::{Happening, HappeningKind, Verdict};
    pub use crate::api::lying::MovingThing;
    pub use crate::api::lying::Thing as LyingThing;
    pub use crate::exports::aims::exports::tachyon::api::aim_handler::{Aim, AimedBlocks};
    pub use crate::exports::animations::exports::tachyon::api::animation_handler::{
        Cue as KeyframeCue, Keyframe, ParticleCue,
    };
    pub use crate::exports::assembly::exports::tachyon::api::assembly_handler::Assembling;
    pub use crate::exports::attacks::exports::tachyon::api::attack_handler::{
        Attack, Attacked, AttackedBlock,
    };
    pub use crate::exports::biomes::exports::tachyon::api::biome_handler::BiomeRequest;
    pub use crate::exports::block_hits::exports::tachyon::api::block_hit_handler::BlockHit;
    pub use crate::exports::blocks::exports::tachyon::api::block_handler::RandomTick;
    pub use crate::exports::bodies::exports::tachyon::api::body_handler::{BodyClick, Contact};
    pub use crate::exports::bone_meals::exports::tachyon::api::bone_meal_handler::Feeding;
    pub use crate::exports::books::exports::tachyon::api::book_handler::{
        AddedPages, AddedSection, Book as MantleBook, BookChange, BookFile, BookPage, BookSection,
        BookText, MadePage, PlacedPage, RemovedPage, ReplacedPage, SectionIcon, SectionPages,
    };
    pub use crate::exports::carries::exports::tachyon::api::carry_handler::{
        BlockLift, EntityLift, LiftedLoad, Load,
    };
    pub use crate::exports::carvers::exports::tachyon::api::carver_handler::{
        CarveRequest, CarverStart,
    };
    pub use crate::exports::chunks::exports::tachyon::api::chunk_handler::ChunkArrival;
    pub use crate::exports::click::exports::tachyon::api::click_handler::BlockClick;
    pub use crate::exports::click_guesses::exports::tachyon::api::click_guess_handler::{
        ClickGuess, ClickedBlock, OwnClick,
    };
    pub use crate::exports::crafting::exports::tachyon::api::crafting_handler::{
        CraftingGrid, GridCraft,
    };
    pub use crate::exports::crafting_windows::exports::tachyon::api::crafting_window_handler::{
        Ask, PatternClick, PatternDeed, PatternGift, PlanWish,
    };
    pub use crate::exports::damage::exports::tachyon::api::damage_handler::{
        BlowAnswer, BlowChange, DamageBlow,
    };
    pub use crate::exports::dig::exports::tachyon::api::dig_handler::{BrokenBlock, Wearing};
    pub use crate::exports::dig_progress::exports::tachyon::api::dig_progress_handler::DigChange;
    pub use crate::exports::dig_speed::exports::tachyon::api::dig_speed_handler::DigStart;
    pub use crate::exports::dispensers::exports::tachyon::api::dispense_handler::{
        Dispensed, Dispensing,
    };
    pub use crate::exports::entity_hits::exports::tachyon::api::entity_hit_handler::EntityHit;
    pub use crate::exports::entity_menus::exports::tachyon::api::entity_menu_handler::MenuPress;
    pub use crate::exports::features::exports::tachyon::api::feature_handler::FeaturePlace;
    pub use crate::exports::fluid_offers::exports::tachyon::api::fluid_offer_handler::FluidOffer;
    pub use crate::exports::fluid_stores::exports::tachyon::api::fluid_store_handler::{
        FluidStore, StoreMove, StoreTank, StoreTanks,
    };
    pub use crate::exports::frames::exports::tachyon::api::frame_handler::Frame;
    pub use crate::exports::generators::exports::tachyon::api::generator_handler::ChunkRequest;
    pub use crate::exports::gui::exports::tachyon::api::gui_handler::{
        GuiEvent, KeyPress, Pointer, Press, Scroll, Typed,
    };
    pub use crate::exports::hands::exports::tachyon::api::hands_handler::{HandMoment, HandUse};
    pub use crate::exports::harvest::exports::tachyon::api::harvest_handler::{
        ExperienceDrop, Harvest,
    };
    pub use crate::exports::hurt::exports::tachyon::api::hurt_handler::{DealtHit, HurtHit};
    pub use crate::exports::impact::exports::tachyon::api::impact_handler::{
        ImpactAnswer, ShotImpact,
    };
    pub use crate::exports::ingredients::exports::tachyon::api::ingredient_handler::IngredientItems;
    pub use crate::exports::input::exports::tachyon::api::input_handler::WorldInput;
    pub use crate::exports::inventories::exports::tachyon::api::inventory_handler::Holder;
    pub use crate::exports::items::exports::tachyon::api::item_handler::{
        Carried, Ending, ItemUse, Place as CarriedPlace, Press as ItemPress,
        Reaction as ItemReaction, Strike,
    };
    pub use crate::exports::keyboards::exports::tachyon::api::keyboard_handler::{
        DroppedFile, KeyStroke, KeyboardEvent,
    };
    pub use crate::exports::launch::exports::tachyon::api::launch_handler::LaunchedShot;
    pub use crate::exports::layouts::exports::tachyon::api::layout_handler::{
        LaidBlock, LaidEntity, LaidPiece, Layout, LayoutPiece, LayoutRequest, PieceRequest,
        StartCell,
    };
    pub use crate::exports::lightning::exports::tachyon::api::lightning_handler::Bolt;
    pub use crate::exports::lightning_spawn::exports::tachyon::api::lightning_spawn_handler::BoltSpawn;
    pub use crate::exports::logins::exports::tachyon::api::login_handler::{
        Attempt as LoginAttempt, Verdict as LoginVerdict,
    };
    pub use crate::exports::loot::exports::tachyon::api::loot_handler::{
        LootCall, LootContext, LootEntity, MobLoot,
    };
    pub use crate::exports::looting::exports::tachyon::api::looting_handler::Kill;
    pub use crate::exports::machine_settle::exports::tachyon::api::machine_settle_handler::Settled;
    pub use crate::exports::machines::exports::tachyon::api::machine_handler::{
        MachineEvent, Placed, Pressed, Used,
    };
    pub use crate::exports::maps::exports::tachyon::api::map_handler::{MapClick, MapEvent};
    pub use crate::exports::menu_slots::exports::tachyon::api::menu_slot_handler::{
        ShownTake, ShownTakeKind, ShownTaken,
    };
    pub use crate::exports::merchants::exports::tachyon::api::merchant_handler::{
        Bargain, Deed as BargainDeed,
    };
    pub use crate::exports::mobs::exports::tachyon::api::mob_handler::{
        Arrival, Click, Death, Hit, Reaction,
    };
    pub use crate::exports::motion::exports::tachyon::api::motion_handler::{Jump, Landing};
    pub use crate::exports::notes::exports::tachyon::api::note_handler::PlayedNote;
    pub use crate::exports::old_data::exports::tachyon::api::old_data_handler::OldMachine;
    pub use crate::exports::old_entities::exports::tachyon::api::old_entity_handler::OldEntity;
    pub use crate::exports::old_items::exports::tachyon::api::old_item_handler::OldItem;
    pub use crate::exports::own_uses::exports::tachyon::api::own_use_handler::AirUse;
    pub use crate::exports::physics::exports::tachyon::api::physics_handler::{
        Impact as BodyImpact, Knock as BlockKnock, Passage as BodyPassage, Surface as BlockSurface,
    };
    pub use crate::exports::picks::exports::tachyon::api::pick_handler::BlockPick;
    pub use crate::exports::pickup::exports::tachyon::api::pickup_handler::Pickup;
    pub use crate::exports::portal::exports::tachyon::api::portal_handler::{
        PortalAnswer, PortalExit, PortalKind, PortalTrip,
    };
    pub use crate::exports::rails::exports::tachyon::api::rail_handler::RailPass;
    pub use crate::exports::schematics::exports::tachyon::api::schematic_handler::{
        Failure, Finish, Progress, SchematicEvent,
    };
    pub use crate::exports::shot::exports::tachyon::api::shot_handler::{
        ShotAnswer, ShotHit, ShotTarget, StruckBlock,
    };
    pub use crate::exports::shot_tick::exports::tachyon::api::shot_tick_handler::TickedShot;
    pub use crate::exports::sleep::exports::tachyon::api::sleep_handler::{
        BedAnswer, BedWays, Bedtime, Waking,
    };
    pub use crate::exports::slots::exports::tachyon::api::slot_handler::{
        Gesture, SlotAnswer, SlotClick, SlotEvent,
    };
    pub use crate::exports::spared::exports::tachyon::api::spared_handler::SparedHit;
    pub use crate::exports::stacking::exports::tachyon::api::stacking_handler::{
        StackClick, Stacked,
    };
    pub use crate::exports::stations::exports::tachyon::api::station_handler::{
        Forged, Forges, Forging, Grinding, Grinds, Ground,
    };
    pub use crate::exports::steers::exports::tachyon::api::steer_handler::{
        Going as SteerGoing, SteeredMob, Walk as SteerWalk, Way as SteerWay,
    };
    pub use crate::exports::steps::exports::tachyon::api::step_handler::Step;
    pub use crate::exports::structures::exports::tachyon::api::structure_handler::{
        ProcessedBlock, ProcessorRun, StructureBlock, StructureBuild,
    };
    pub use crate::exports::suggestions::exports::tachyon::api::suggestion_handler::{
        Suggestion, SuggestionAsk,
    };
    pub use crate::exports::teleport::exports::tachyon::api::teleport_handler::{
        TeleportAnswer, TeleportCause, Teleporting,
    };
    pub use crate::exports::terminals::exports::tachyon::api::terminal_handler::Deed;
    pub use crate::exports::tnt::exports::tachyon::api::tnt_handler::LitTnt;
    pub use crate::exports::tooltip_things::exports::tachyon::api::tooltip_things_handler::{
        ShownThing, ThingsRow,
    };
    pub use crate::exports::tooltips::exports::tachyon::api::tooltip_handler::Tooltip;
    pub use crate::exports::touches::exports::tachyon::api::touch_handler::Touch;
    pub use crate::exports::transfers::exports::tachyon::api::transfer_handler::Transfer;
    pub use crate::exports::trees::exports::tachyon::api::tree_handler::TreeGrowth;
    pub use crate::exports::use_on::exports::tachyon::api::use_on_handler::{
        ItemOnBlock, UseResult,
    };
}

/// What most mods use.
pub mod prelude {
    pub use crate::api::commands::{ArgumentKind, Invocation, reply, report};
    pub use crate::api::events::{
        Event, EventKind, Filter, Outcome, subscribe, subscribe_filtered,
    };
    pub use crate::api::host::current_side;
    pub use crate::api::types::{
        BlockPos, ConfigValue, Direction, Entity, GameMode, Hand, ItemStack, Player, Rotation,
        Side, Text, Vec3,
    };
    pub use crate::api::{
        background, builds, carrying, catalog, channel, commands, crafting_windows, database,
        effects, emitters, entities, entity_menus, events_next, files, food, forms, game, gui,
        happenings, held_looks, held_models, hud, inventory, items, keyboard, keys, lenses, lights,
        living, logins, look_parts, lying, machines, maps, menus, merchants, mobs, mods, moving,
        networks, overlays, pack_files, permissions, physics, projectiles, pulses, recipes,
        registries, resource_files, riding, scene, scheduler, schematics, screens, settings,
        sheets, sound_streams, storage, terminals, text_grids, textures, view, web, world,
    };
    pub use crate::events::*;
    pub use crate::{
        Aims, Assembly, Attacks, Background, BeamLook, Biomes, BlockHits, Blocks, Blows, Bodies,
        BoneMeals, Carries, Carvers, Chunks, ClickGuesses, Clicks, Column, Command, Config,
        Crafting, CraftingWindows, Cuts, DataReload, Dig, DigProgress, DigSpeed, Dispensers,
        Drawing, EachFrame, Effects, EntityHits, EntityMenus, EventsNext, Expiry, Features,
        FluidOffers, FluidStores, Frames, Generators, Gui, Hands, Happenings, Harvests, Hook,
        Hurts, Impacts, Ingredients, Input, Inventories, ItemPredicates, Items, Keyboard, Launches,
        Layouts, Lightning, LightningSpawns, LivingBodies, Logins, Loot, Lootings, Lying,
        LyingTicks, MachineLife, MachineSettle, MachineWorld, Machines, Maps, MenuSlot, MenuSlots,
        MenuText, Menus, Merchants, Mobs, Mod, Motion, Notes, OldData, OldEntities, OldItems,
        OwnUses, Picks, Pickups, Portals, Rails, ResourceReload, Schematics, Settings, ShotTicks,
        Shots, Slots, SparedHits, Stacking, Stations, Steers, Steps, StripPoint, Structures,
        Styled, Suggestions, Teleports, Terminals, Tiles, Tnt, TooltipThings, Tooltips, Touches,
        Transfers, Trees, UseOn, Web, WindowTicks, argument, flags, identifier, item_or_tag,
        literal, long_argument, number_argument, snbt_argument,
    };
    pub use crate::{debug, error, info, warn};
}

/// Writes a line to the game's log: `info!("{} homes", homes.len())`.
#[macro_export]
macro_rules! info {
    ($($text:tt)*) => {
        $crate::api::log::write($crate::api::log::Level::Info, &format!($($text)*))
    };
}

/// Writes a warning to the game's log.
#[macro_export]
macro_rules! warn {
    ($($text:tt)*) => {
        $crate::api::log::write($crate::api::log::Level::Warn, &format!($($text)*))
    };
}

/// Writes an error to the game's log.
#[macro_export]
macro_rules! error {
    ($($text:tt)*) => {
        $crate::api::log::write($crate::api::log::Level::Error, &format!($($text)*))
    };
}

/// Writes a line to the game's log that is hidden by default.
#[macro_export]
macro_rules! debug {
    ($($text:tt)*) => {
        $crate::api::log::write($crate::api::log::Level::Debug, &format!($($text)*))
    };
}
