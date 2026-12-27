//! Scout: a client mod on the Rust SDK. It needs nothing on the server.
//!
//! - It reads the world the client knows (`world`, `view`) and draws in it (`scene`): `L` marks
//!   the blocks around the player where monsters can appear at night, `B` puts a marker where
//!   the player stands, seen through walls with the distance to it, its name lying flat on its
//!   top and a compass flat on its north face (API 0.4.138), and `V` stands a map of the
//!   land where the player looks, a texture the mod paints itself (`textures`).
//! - `G` turns a beam on and off from the player's hand to what they look at (API 0.4.150). The client
//!   moves it in every frame; the mod draws it once.
//! - `K` turns a compass in the hand into a scanner (API 0.4.153): the height and the biome stand on it
//!   and tilt with it.
//! - `O` puts a golden frame in place of the outline of the block looked at (API 0.4.232). It goes with
//!   the interface: F1 hides both.
//! - A blow with a compass puts the marker into the block it hits, one in the air where the player
//!   stands (`Attacks`, API 0.4.229).
//! - `U` opens a stopwatch in a window of its own behind which the world stands still (API 0.4.244). There are
//!   no ticks then: the seconds come from `WindowTicks`.
//! - What the crosshair is on stands on the HUD.
//! - The tooltips of items get their id and, with Shift, how the item is called in the API; how many
//!   there are stands right under the name (API 0.4.226).
//! - Its settings are declared in `mod.toml`, so the game has a screen for them. The mod hears
//!   of changes (`Settings`) and writes some itself: the keys and the marker's place.
//!
//! Things are drawn when they change and stay until then: the mod does nothing in most ticks.

use tachyon_sdk::api::view::{Target, get_camera, land_map, looked_at, own_player, show_outline};
use tachyon_sdk::flags::{CONSTANT, GLOWS, LIT, THROUGH, TURNING, WITH_HUD};
use tachyon_sdk::prelude::*;

const DARK_LAYER: u32 = 0;
const MARKER_LAYER: u32 = 1;
const MAP_LAYER: u32 = 2;
const BEAM_LAYER: u32 = 3;
const SCANNER_LAYER: u32 = 4;
const FRAME_LAYER: u32 = 5;

struct Scout {
    config: Config,
    /// Where the marker is: its dimension and block.
    marker: Option<(String, BlockPos)>,
    /// The block the player was in when the dark places were drawn.
    dark_at: Option<BlockPos>,
    /// The dimension the beam shines in.
    beam: Option<String>,
    /// Compasses in the hand show readings.
    scanner: bool,
    /// The block looked at has a golden frame in place of its outline.
    frame: bool,
    /// Twentieths of a second since the stopwatch was opened.
    watch: u32,
}

impl Scout {
    /// Opens the stopwatch: the world stands still behind it, but where others play too.
    fn open_watch(&mut self) -> Result<(), String> {
        self.watch = 0;
        gui::open_window();
        gui::pause_game(true);
        self.draw_watch()
    }

    /// The seconds in a dark box in the corner of the window.
    fn draw_watch(&self) -> Result<(), String> {
        let text = format!("{}.{} s", self.watch / 20, self.watch % 20 / 2);
        // Operations of `gui.draw`: 1 fill, 4 text with a shadow.
        let length = text.len() as u32;
        let ops = [
            1,
            8,
            8,
            60,
            16,
            0xC010_1820,
            4,
            12,
            12,
            0xFF80_FFA0,
            1,
            0,
            0,
            length,
        ];
        gui::draw(gui::Layer::Window, &ops, &text)
    }

    /// Red squares on the ground around the player where no torch shines.
    fn draw_dark(&mut self) -> Result<(), String> {
        let Some(player) = own_player() else {
            return Ok(());
        };
        let here = player.position.block();
        let mut drawing = Drawing::new();
        if self.config.flag("dark.show", false) {
            let radius = self.config.integer("dark.radius", 0) as i32;
            let color = self.config.color("dark.color", 0xFFFF_FFFF);
            // The light of every block is a call of its own, so only one layer of ground counts.
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    let at = |dy| here.offset(dx, dy, dz);
                    let Ok(column) = world::get_blocks(&player.dimension, at(-5), at(4)) else {
                        continue;
                    };
                    let air = |i: usize| {
                        let block = column.blocks.get(i).map(|b| &column.palette[*b as usize]);
                        block.is_some_and(|b| b.ends_with("air"))
                    };
                    // The highest ground with room for a monster above.
                    let ground = (0..8).rev().find(|&i| !air(i) && air(i + 1) && air(i + 2));
                    let Some(ground) = ground else {
                        continue;
                    };
                    let dy = ground as i32 - 4;
                    let light = world::light(&player.dimension, at(dy));
                    if light.is_some_and(|l| l.block == 0) {
                        let (a, b, top) = (dx as f32, dz as f32, dy as f32 + 0.01);
                        let corners = [
                            [a + 0.1, top, b + 0.1],
                            [a + 0.1, top, b + 0.9],
                            [a + 0.9, top, b + 0.9],
                            [a + 0.9, top, b + 0.1],
                        ];
                        drawing.quad(corners, color, 0, "");
                    }
                }
            }
        }
        self.dark_at = Some(here);
        drawing.show(DARK_LAYER, &player.dimension, here.corner())
    }

    /// The marker: a frame around its block, a beam and a name that is seen from anywhere.
    fn draw_marker(&self) -> Result<(), String> {
        let (Some((dimension, at)), Some(camera)) = (&self.marker, get_camera()) else {
            return Ok(());
        };
        let distance = camera.position.distance(at.corner());
        let mut drawing = Drawing::new();
        drawing.cuboid([0.0; 3], [1.0; 3], 0x3040_C0FF, LIT);
        drawing.edges([0.0; 3], [1.0; 3], 0xFF40_C0FF, 3.0, THROUGH);
        drawing.line([0.5, 1.0, 0.5], [0.5, 64.0, 0.5], 0xA040_C0FF, 4.0, 0);
        drawing.item([0.5, 1.6, 0.5], 0.6, 0.0, TURNING, "minecraft:compass");
        drawing.label(
            [0.5, 2.6, 0.5],
            1.0,
            [0xFFFF_FFFF, 0x6000_0000],
            THROUGH | CONSTANT,
            &format!("§bMarker\n§f{distance:.0} m"),
        );
        // API 0.4.138: its name flat on the top, read from above with its top to the north, and a
        // compass flat on the north face, as a storage monitor of AE2 shows its thing.
        let top = [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
        drawing.flat_label([0.5, 1.01, 0.5], top, 0.5, [0xFF40_C0FF, 0], LIT, "Marker");
        let north = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        drawing.flat_item([0.5, 0.5, -0.01], north, 0.6, LIT, "minecraft:compass");
        drawing.show(MARKER_LAYER, dimension, at.corner())
    }

    /// Stands a map of the land around the player on the block the player looks at.
    fn draw_map(&self) -> Result<(), String> {
        let player = own_player().ok_or("there is no world")?;
        let Some(Target::Block(target)) = looked_at() else {
            return Err("look at a block first".into());
        };
        let size = self.config.integer("map.size", 0).clamp(1, 256) as i32;
        let corner = player.position.block().offset(-size / 2, 0, -size / 2);
        // A row more in the north: the shade of a block comes from its northern neighbour.
        let map = land_map(corner.x, corner.z - 1, size as u32, size as u32 + 1, None)?;
        let width = size as usize;
        let mut pixels = Vec::with_capacity(width * width);
        for i in width..map.colors.len() {
            let north = map.heights[i - width];
            let shade = match map.heights[i].cmp(&north) {
                _ if map.depths[i] > 0 => 255 - 10 * map.depths[i].min(12),
                std::cmp::Ordering::Less => 180,
                std::cmp::Ordering::Equal => 220,
                std::cmp::Ordering::Greater => 255,
            };
            let part = |shift: u32| ((map.colors[i] >> shift & 0xFF) * shade / 255) << shift;
            pixels.push(map.colors[i] & 0xFF00_0000 | part(16) | part(8) | part(0));
        }
        textures::put("map", size as u32, size as u32, &pixels)?;
        let mut drawing = Drawing::new();
        // It stands across the line of sight, its picture to the player.
        let turn = player.rotation.yaw.to_radians();
        let (right, up) = ([-turn.cos(), -turn.sin()], 2.0);
        let corner = |side: f32, y: f32| [0.5 + right[0] * side, 1.1 + y, 0.5 + right[1] * side];
        let corners = [
            corner(-1.0, up),
            corner(-1.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, up),
        ];
        drawing.quad(corners, 0xFFFF_FFFF, 0, "scout:map");
        for i in 0..4 {
            drawing.line(corners[i], corners[(i + 1) % 4], 0xFF30_2010, 4.0, 0);
        }
        let stairs = "minecraft:oak_stairs[facing=east]";
        drawing.block([0.3, 1.0, 0.3], 0.4, LIT, stairs);
        drawing.show(MAP_LAYER, &player.dimension, target.pos.corner())
    }

    /// What the crosshair is on.
    fn draw_info(&self) {
        let text = match looked_at() {
            _ if !self.config.flag("info", false) => String::new(),
            Some(Target::Block(target)) => target.block.split('[').next().unwrap_or("").to_owned(),
            Some(Target::Entity(entity)) => match entity.health {
                Some(health) => format!("{} ({health:.0})", entity.name),
                None => entity.name,
            },
            None => String::new(),
        };
        hud::set_text(&text);
    }

    /// The marker stands in the config as a text: dimension and block.
    fn read_marker(&mut self) {
        let text = self.config.text("marker", "");
        let mut parts = text.split(' ');
        let dimension = parts.next().unwrap_or_default().to_owned();
        let numbers: Vec<i32> = parts.filter_map(|p| p.parse().ok()).collect();
        self.marker = match numbers[..] {
            [x, y, z] => Some((dimension, BlockPos::new(x, y, z))),
            _ => None,
        };
    }

    /// Puts the marker into a block, without one where the player stands.
    fn set_marker(&mut self, at: Option<BlockPos>) -> Result<(), String> {
        let player = own_player().ok_or("there is no world")?;
        let at = at.unwrap_or_else(|| player.position.block());
        let text = format!("{} {} {} {}", player.dimension, at.x, at.y, at.z);
        self.set("marker", text.into())?;
        self.read_marker();
        self.draw_marker()
    }

    /// Turns the beam on or off. Its ends hang on the player, so it is drawn once and follows.
    fn turn_beam(&mut self) -> Result<(), String> {
        let player = own_player().ok_or("there is no world")?;
        let mut drawing = Drawing::new();
        if let Some(dimension) = self.beam.take() {
            return drawing.show(BEAM_LAYER, &dimension, player.position);
        }
        let look = BeamLook {
            width: 0.12,
            length: 0.0,
            speed: 0.0,
            color: 0xC040_C0FF,
            flags: GLOWS,
            texture: "",
        };
        let aim = Hook::Aim(&player.uuid, 24.0);
        drawing.beam(Hook::Hand(&player.uuid, [0.0; 3]), aim, look);
        // A spark that turns where the beam ends.
        drawing.follow(aim);
        let frames = Frames {
            count: 1,
            ticks: 1.0,
            spin: 180.0,
        };
        let star = "minecraft:particle/glint";
        drawing.moving_picture([0.0; 3], [0.4, 0.4], 0xFF80_E0FF, GLOWS, frames, star);
        drawing.show(BEAM_LAYER, &player.dimension, player.position)?;
        self.beam = Some(player.dimension);
        Ok(())
    }

    /// Writes the readings on the compass in the main hand. They lie on the item, so only new
    /// numbers need a new drawing.
    fn draw_scanner(&mut self) -> Result<(), String> {
        let Some(player) = own_player() else {
            return Ok(());
        };
        let mut drawing = Drawing::new();
        if self.scanner {
            let at = player.position.block();
            drawing.on_item(&player.uuid, false, "minecraft:compass");
            // Just before the front of the item.
            let (dark, front) = (0xC010_1820, 0.56);
            let corners = [[0.15, 0.72], [0.15, 0.3], [0.85, 0.3], [0.85, 0.72]];
            let corners = corners.map(|[x, y]| [x, y, front]);
            drawing.quad(corners, dark, 0, "");
            let line = format!("y {}\n{} {}", at.y, at.x, at.z);
            drawing.label([0.5, 0.51, front + 0.01], 0.6, [0xFF80_FFA0, 0], 0, &line);
        }
        drawing.show(SCANNER_LAYER, &player.dimension, player.position)
    }

    /// A frame around the block looked at in place of the game's outline (API 0.4.232): while there is
    /// one, the outline is put away.
    fn draw_frame(&self) -> Result<(), String> {
        let Some(player) = own_player() else {
            return Ok(());
        };
        let mut drawing = Drawing::new();
        let mut at = player.position;
        if let (true, Some(Target::Block(target))) = (self.frame, looked_at()) {
            drawing.edges([-0.01; 3], [1.01; 3], 0xFFFF_C040, 3.0, WITH_HUD);
            at = target.pos.corner();
        }
        show_outline(drawing.is_empty());
        drawing.show(FRAME_LAYER, &player.dimension, at)
    }

    /// Changes a setting, in the file too.
    fn set(&mut self, key: &str, value: ConfigValue) -> Result<(), String> {
        settings::set(key, &value)?;
        self.config = Config::current();
        Ok(())
    }

    fn tick(&mut self, tick: u64) -> Result<(), String> {
        let moved = self.dark_at != own_player().map(|p| p.position.block());
        // Torches change the light while the player stands still.
        if self.config.flag("dark.show", false)
            && (moved && tick.is_multiple_of(5) || tick.is_multiple_of(40))
        {
            self.draw_dark()?;
        }
        if tick.is_multiple_of(10) {
            self.draw_marker()?;
        }
        if tick.is_multiple_of(2) {
            self.draw_info();
        }
        if self.scanner && tick.is_multiple_of(5) {
            self.draw_scanner()?;
        }
        if self.frame {
            self.draw_frame()?;
        }
        Ok(())
    }
}

impl Mod for Scout {
    fn start(config: Config) -> Result<Self, String> {
        keys::register("dark", "key.keyboard.l", "Dark places")?;
        keys::register("marker", "key.keyboard.b", "Put the marker here")?;
        keys::register("map", "key.keyboard.v", "Stand a map there")?;
        keys::register("beam", "key.keyboard.g", "Beam from the hand")?;
        keys::register("scanner", "key.keyboard.k", "Readings on a compass")?;
        keys::register("frame", "key.keyboard.o", "Frame of the block looked at")?;
        keys::register("watch", "key.keyboard.u", "Stopwatch")?;
        subscribe(&[EventKind::Tick, EventKind::Connected]);
        Ok(Self {
            config,
            marker: None,
            dark_at: None,
            beam: None,
            scanner: false,
            frame: false,
            watch: 0,
        })
    }

    fn event(&mut self, event: Event) -> Outcome {
        let done = match event {
            Event::Connected => {
                self.read_marker();
                Ok(())
            }
            Event::Tick(tick) => self.tick(tick),
            Event::KeyPressed(key) => match &*key {
                "dark" => {
                    let on = !self.config.flag("dark.show", false);
                    self.set("dark.show", on.into())
                        .and_then(|()| self.draw_dark())
                }
                "marker" => self.set_marker(None),
                "beam" => self.turn_beam(),
                "scanner" => {
                    self.scanner = !self.scanner;
                    self.draw_scanner()
                }
                "frame" => {
                    self.frame = !self.frame;
                    self.draw_frame()
                }
                "watch" => self.open_watch(),
                _ => self.draw_map(),
            },
            _ => Ok(()),
        };
        if let Err(problem) = done {
            info!("{problem}");
        }
        Outcome::Pass
    }
}

impl Settings for Scout {
    fn settings_changed(&mut self, changed: Config) {
        self.config = Config::current();
        let mut done = Ok(());
        if changed.has("dark") {
            done = self.draw_dark();
        }
        if changed.has("marker") {
            self.read_marker();
            done = done.and(self.draw_marker());
        }
        self.draw_info();
        if let Err(problem) = done {
            info!("{problem}");
        }
    }
}

impl Attacks for Scout {
    fn attacked(&mut self, attack: Attack) {
        if attack.item.item != "minecraft:compass" {
            return;
        }
        let done = match attack.target {
            Attacked::Block(struck) => self.set_marker(Some(struck.pos)),
            Attacked::Nothing => self.set_marker(None),
            Attacked::Entity(_) => Ok(()),
        };
        if let Err(problem) = done {
            info!("{problem}");
        }
    }
}

impl WindowTicks for Scout {
    fn window_tick(&mut self) {
        self.watch += 1;
        // The tenths change every other tick.
        if self.watch.is_multiple_of(2)
            && let Err(problem) = self.draw_watch()
        {
            info!("{problem}");
        }
    }
}

impl Tooltips for Scout {
    fn tooltip(&mut self, of: Tooltip) -> Vec<Text> {
        let mut lines = Vec::new();
        if of.item.count >= 2 {
            let pieces = format!("{} pieces", of.item.count);
            lines.push(Styled::new(&pieces).color("dark_aqua").into());
            // Above the enchantments and attributes; the rest stands below them.
            keys::first_in_tooltip(1);
        }
        lines.push(Text::from(format!("§8{}", of.item.item)));
        if of.shift && !of.item.components.is_empty() {
            lines.push(format!("§8{}", of.item.components).into());
        }
        lines
    }
}

tachyon_sdk::run!(Scout, settings, tooltips, attacks, window_ticks);
