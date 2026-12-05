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
    pub restarting: bool,

    pub test_bool: bool,
    pub test_number: u32,
    pub test_number2: u32,
    pub test_string: String,
}

impl AppState {
    pub fn new(theme: Theme, text_manager: TextManager, text_state: Text) -> Self {
        Self {
            theme,
            text_manager,
            settings_open: false,
            text_state,
            restarting: false,

            test_bool: false,
            test_number: 12,
            test_number2: 6,
            test_string: "initial".to_string(),
        }
    }
}
