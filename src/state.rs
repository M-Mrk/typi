use gpui::Hsla;

pub struct Theme {
    pub background: Hsla,
    pub menu_bgr: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub text_error: Hsla,
    pub text_highlight: Hsla,
}

pub struct AppState {
    pub theme: Theme,
    pub settings_open: bool,
}

impl AppState {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            settings_open: false,
        }
    }
}
