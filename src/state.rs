use std::time::Duration;

use crate::{Text, Theme, text_manager::TextManager, theme::ThemeManager};

pub struct AppState {
    pub theme_manager: ThemeManager,
    pub theme: Theme,
    pub text_manager: TextManager,
    pub text_state: Text,
    pub settings_open: bool,

    pub animations: bool,
}

impl AppState {
    pub fn new(theme_manager: ThemeManager, text_manager: TextManager) -> Self {
        let text_state = text_manager.get_text();
        let theme = theme_manager.get_theme();
        Self {
            theme_manager,
            theme,
            text_manager,
            settings_open: false,
            text_state,

            animations: true,
        }
    }

    pub fn get_short_anim_dur(&self) -> Duration {
        if self.animations {
            Duration::from_millis(200)
        } else {
            Duration::ZERO
        }
    }

    pub fn select_text(&mut self, name: String) {
        if self.text_manager.set_selected_text(name).is_ok() {
            self.text_state = self.text_manager.get_text();
        }
    }

    pub fn select_theme(&mut self, name: String) {
        if self.theme_manager.set_selected_theme(name).is_ok() {
            self.theme = self.theme_manager.get_theme();
        }
    }

    pub fn restart(&mut self) {
        println!("Restarting text!");
        self.text_state = self.text_manager.get_text();
    }
}
