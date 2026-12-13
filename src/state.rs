//! responsible for all values, which are accessed across the app

use std::time::Duration;

use crate::{
    PersistenceManager, Text, Theme, persistence::PersistenceStateData, text_manager::TextManager,
    theme::ThemeManager,
};

pub struct AppState {
    peristance_manager: PersistenceManager,
    pub theme_manager: ThemeManager,
    pub theme: Theme,
    pub text_manager: TextManager,
    pub text_state: Text,

    pub settings_open: bool,

    pub animations: bool,
}

impl From<&AppState> for PersistenceStateData {
    fn from(value: &AppState) -> Self {
        Self {
            selected_theme: value.theme_manager.selected_theme,

            selected_text: value.text_manager.selected_text,
            words_per_row: value.text_manager.words_per_row,
            words_in_window: value.text_manager.words_in_window,

            animations: value.animations,
        }
    }
}

const IS_DEBUG_BUILD: bool = cfg!(debug_assertions);
impl AppState {
    pub fn new(theme_manager: ThemeManager, text_manager: TextManager) -> Self {
        let text_state = text_manager.get_text();
        let theme = theme_manager.get_theme();
        Self {
            // save settings right next to binary when as debug
            peristance_manager: PersistenceManager::new(IS_DEBUG_BUILD),
            theme_manager,
            theme,
            text_manager,
            settings_open: false,
            text_state,

            animations: true,
        }
    }

    /// Returns the duration to be used for short animations or a ZERO duration if animations are
    /// disabled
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

    /// Restart the text
    pub fn restart(&mut self) {
        println!("Restarting text!");
        self.text_state = self.text_manager.get_text();
    }

    /// Save settings to disk
    pub fn save(&self) {
        if let Err(e) = self.peristance_manager.save(self) {
            eprintln!("Failed to save settings to disk, due to: {}", e);
        }
    }

    /// Load settings from disk
    pub fn load(&mut self) {
        let persistence_manager = self.peristance_manager.clone();
        if let Err(e) = persistence_manager.load(self) {
            eprintln!("Failed to load settings from disk, due to: {}", e)
        }
    }
}
