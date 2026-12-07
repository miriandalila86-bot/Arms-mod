wit_bindgen::generate!({
    world: "horizon-ui-mod",
    path: "horizon.wit",
});

use std::cell::Cell;

use exports::horizon::mods::events::{Guest as Events, Registration};
use exports::horizon::mods::ui_events::Guest as UiEvents;
use horizon::mods::log::{write, Level};
use horizon::mods::render::set_hand_size;

const HAND_SIZE: f32 = 0.7;
const REAPPLY_EVERY: u64 = 100;

thread_local! {
    static LOGGED: Cell<bool> = Cell::new(false);
}

struct ArmsMod;

impl Events for ArmsMod {
    fn init() -> Result<Registration, String> {
        Ok(Registration {
            commands: Vec::new(),
            tick: true,
            frame: false,
            chat: false,
        })
    }

    fn tick(tick: u64) {
        if tick % REAPPLY_EVERY == 0 {
            set_hand_size(HAND_SIZE);
            LOGGED.with(|logged| {
                if !logged.get() {
                    logged.set(true);
                    write(Level::Info, &format!("tamanho dos bracos: {}", HAND_SIZE));
                }
            });
        }
    }

    fn command(_name: String, _args: String) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn chat(_text: String) {}
}

impl UiEvents for ArmsMod {
    fn select(_id: u32, _row: u32) {}
    fn closed() {}
    fn settings_opened() {}
}

export!(ArmsMod);
