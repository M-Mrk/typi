use gpui::{Font, Hsla};

use crate::TextState;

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
    pub text_state: TextState,
    pub settings_open: bool,
}

impl AppState {
    pub fn new(theme: Theme, text_state: TextState) -> Self {
        Self {
            theme,
            settings_open: false,
            text_state,
        }
    }
}
