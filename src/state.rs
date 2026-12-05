use gpui::{Font, Hsla};

use crate::{Text, text_manager::TextManager};

#[derive(Clone)]
pub struct Theme {
    pub background: Hsla,
    pub menu_bgr: Hsla,
    pub font: Font,
    pub primary: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub text_error: Hsla,
    pub cursor_highlight: Hsla,
    pub text_font: Font,
}

pub struct AppState {
    pub theme: Theme,
    pub text_manager: TextManager,
    pub text_state: Text,
    pub settings_open: bool,
}

impl AppState {
    pub fn new(theme: Theme, text_manager: TextManager) -> Self {
        let text_state = text_manager.get_text();
        Self {
            theme,
            text_manager,
            settings_open: false,
            text_state,
        }
    }

    pub fn select_text(&mut self, name: String) {
        if self.text_manager.set_selected_text(name).is_ok() {
            self.text_state = self.text_manager.get_text()
        }
    }

    pub fn restart(&mut self) {
        println!("Restarting text!");
        self.text_state = self.text_manager.get_text();
    }
}
