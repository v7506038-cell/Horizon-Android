use horizon_mod_sdk::{
    Mod, Registration, chat, game, hud, input,
    ui::{self, ButtonWidget, TextWidget, Widget},
};

const KEYBINDS: &[(&str, &str)] = &[
    ("R", "key.keyboard.r"),
    ("F", "key.keyboard.f"),
    ("V", "key.keyboard.v"),
    ("G", "key.keyboard.g"),
    ("X", "key.keyboard.x"),
];

const DELAYS: &[(&str, u32)] = &[
    ("Sword 1.9+ (12 ticks)", 12),
    ("Fast (6 ticks)", 6),
    ("Spam (2 ticks)", 2),
];

struct KillAura {
    enabled: bool,
    bind_index: usize,
    delay_index: usize,
    cooldown: u32,
    key_was_down: bool,
}

impl KillAura {
    fn current_bind(&self) -> (&'static str, &'static str) {
        KEYBINDS[self.bind_index]
    }

    fn current_delay(&self) -> (&'static str, u32) {
        DELAYS[self.delay_index]
    }

    fn update_hud(&self) {
        if self.enabled {
            let (bind_name, _) = self.current_bind();
            hud::set_panel(
                hud::Corner::TopLeft,
                &[hud::Line {
                    text: format!("KillAura [{}]: ON", bind_name),
                    color: 0xFF4444,
                }],
            );
        } else {
            hud::clear();
        }
    }

    fn push_settings(&self) {
        let status_label = if self.enabled {
            "Status: ENABLED (ON)"
        } else {
            "Status: DISABLED (OFF)"
        };
        let (bind_name, _) = self.current_bind();
        let (delay_name, _) = self.current_delay();

        ui::set_settings(&[
            Widget::Text(TextWidget {
                id: 1,
                text: "KillAura Settings".into(),
                color: 0xFF5555,
            }),
            Widget::Button(ButtonWidget {
                id: 2,
                label: status_label.into(),
            }),
            Widget::Button(ButtonWidget {
                id: 3,
                label: format!("Bind Key: {}", bind_name),
            }),
            Widget::Button(ButtonWidget {
                id: 4,
                label: format!("Attack Speed: {}", delay_name),
            }),
        ]);
    }
}

impl Mod for KillAura {
    fn init() -> Result<(Self, Registration), String> {
        Ok((
            Self {
                enabled: false,
                bind_index: 0,
                delay_index: 0,
                cooldown: 0,
                key_was_down: false,
            },
            Registration::new().on_tick(),
        ))
    }

    fn tick(&mut self, _tick: u64) {
        let (_, key_code) = self.current_bind();
        let key_down = input::is_key_down(key_code);

        if key_down && !self.key_was_down {
            self.enabled = !self.enabled;
            self.update_hud();
            let state_str = if self.enabled { "ON" } else { "OFF" };
            chat::show(&format!("KillAura: {}", state_str));
        }
        self.key_was_down = key_down;

        if !self.enabled || game::get_player().is_none() {
            return;
        }

        if self.cooldown > 0 {
            self.cooldown -= 1;
            return;
        }

        // Если прицел не упирается в близкий блок — наносим удар
        if game::raycast(3.5).is_none() {
            input::attack();
            let (_, delay) = self.current_delay();
            self.cooldown = delay;
        }
    }

    fn ui_settings_opened(&mut self) {
        self.push_settings();
    }

    fn ui_select(&mut self, id: u32, _row: u32) {
        match id {
            2 => {
                self.enabled = !self.enabled;
                self.update_hud();
            }
            3 => {
                self.bind_index = (self.bind_index + 1) % KEYBINDS.len();
                self.update_hud();
            }
            4 => {
                self.delay_index = (self.delay_index + 1) % DELAYS.len();
            }
            _ => {}
        }
        self.push_settings();
    }
}

horizon_mod_sdk::export_mod!(KillAura);
              
