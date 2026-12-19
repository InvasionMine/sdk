//! Clock: a client mod. It draws a small panel in the top right corner of the HUD with the time
//! since the game started, `K` shows or hides it and `J` opens its screen with two buttons.
//! Nothing here touches the world, so it works on any server.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use std::sync::atomic::{AtomicBool, Ordering};

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::Invocation;
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::hud::{Anchor, DrawOp, RectOp, TextOp, draw};
use tachyon::api::screens::{Button, Screen, Widget, close, open};
use tachyon::api::types::ConfigEntry;
use tachyon::api::{host, keys};

static HIDDEN: AtomicBool = AtomicBool::new(false);

/// `mm:ss` for client ticks.
fn clock(ticks: u64) -> String {
    let seconds = ticks / 20;
    format!("{:02}:{:02}", seconds / 60 % 60, seconds % 60)
}

fn redraw(ticks: u64) {
    if HIDDEN.load(Ordering::Relaxed) {
        draw(&[]);
        return;
    }
    draw(&[
        DrawOp::Rect(RectOp {
            anchor: Anchor::TopRight,
            x: 2,
            y: 2,
            width: 44,
            height: 13,
            color: 0x8000_0000,
        }),
        DrawOp::Text(TextOp {
            anchor: Anchor::TopRight,
            x: 6,
            y: 4,
            text: clock(ticks),
            color: 0xFFFF_E080,
            shadow: true,
        }),
    ]);
}

struct Clock;

impl Guest for Clock {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        keys::register("toggle", "key.keyboard.k", "Show or hide the clock")?;
        keys::register("menu", "key.keyboard.j", "Open the clock's screen")?;
        subscribe(&[EventKind::Tick]);
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            // The panel changes once a second.
            Event::Tick(tick) if tick % 20 == 1 => redraw(tick),
            Event::KeyPressed(key) if key == "toggle" => {
                HIDDEN.fetch_xor(true, Ordering::Relaxed);
                redraw(host::current_tick());
            }
            Event::KeyPressed(key) if key == "menu" => open(&Screen {
                title: "Clock".into(),
                widgets: vec![
                    Widget::Label(format!("Playing for {}", clock(host::current_tick()))),
                    Widget::Button(Button {
                        id: "show".into(),
                        label: "Show the clock".into(),
                    }),
                    Widget::Button(Button {
                        id: "hide".into(),
                        label: "Hide the clock".into(),
                    }),
                ],
            }),
            Event::ScreenAction(button) => {
                HIDDEN.store(button == "hide", Ordering::Relaxed);
                redraw(host::current_tick());
                close();
            }
            _ => {}
        }
        Outcome::Pass
    }

    fn command(_invocation: Invocation) -> Result<i32, String> {
        Err("the clock has no commands".into())
    }
}

export!(Clock);
