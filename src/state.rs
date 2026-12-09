use anyhow::Result;
use std::time::Duration;

use crate::{
    PersistanceManager, Text, Theme, persistence::PersistanceStateData, text_manager::TextManager,
    theme::ThemeManager,
};

pub struct AppState {
    peristance_manager: PersistanceManager,
    pub theme_manager: ThemeManager,
    pub theme: Theme,
    pub text_manager: TextManager,
    pub text_state: Text,
    pub settings_open: bool,

    pub animations: bool,
}

impl From<&AppState> for PersistanceStateData {
    fn from(value: &AppState) -> Self {
        Self {}
    }
}

const IS_DEBUG_BUILD: bool = cfg!(debug_assertions);
impl AppState {
    pub fn new(theme_manager: ThemeManager, text_manager: TextManager) -> Self {
        let text_state = text_manager.get_text();
        let theme = theme_manager.get_theme();
        Self {
            peristance_manager: PersistanceManager::new(IS_DEBUG_BUILD),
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

    fn save_self(&self) {
        if let Err(e) = self.peristance_manager.save(self) {
            eprintln!("Failed to safe settings, due to: {}", e);
        }
    }

    fn load_self(&mut self) {
        let data: Option<PersistanceStateData> = self
            .peristance_manager
            .load()
            .map_err(|e| -> Result<Option<PersistanceStateData>> {
                eprintln!("Failed to load settings from file, due to: {}", e);
                Ok(None)
            })
            .unwrap();

        // Update self based on data here:
    }
}
