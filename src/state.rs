use gpui::{Font, Hsla};

use crate::Text;

#[derive(Clone)]
pub struct Theme {
    pub background: Hsla,
    pub menu_bgr: Hsla,
    pub font: Font,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub text_error: Hsla,
    pub text_highlight: Hsla,
    pub text_font: Font,
}

#[derive(Clone)]
pub struct AppState {
    pub theme: Theme,
    pub text_state: Text,
    pub settings_open: bool,
}

impl AppState {
    pub fn new(theme: Theme, text_state: Text) -> Self {
        Self {
            theme,
            settings_open: false,
            text_state,
        }
    }
}
