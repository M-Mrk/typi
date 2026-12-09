use gpui::{Font, Hsla, hsla};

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

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: hsla(0.6111, 0.20, 0.10, 1.0),
            menu_bgr: hsla(0.6111, 0.18, 0.15, 1.0),
            font: Font {
                family: "Space Mono".into(),
                ..Default::default()
            },
            primary: hsla(0.7444, 1.0, 0.45, 1.0),

            text: hsla(0.5833, 0.20, 0.95, 1.0),
            text_muted: hsla(0.5972, 0.12, 0.65, 1.0),
            text_error: hsla(0.0000, 0.75, 0.65, 0.5),
            cursor_highlight: hsla(0.5417, 0.90, 0.60, 0.15),
            text_font: Font {
                family: "JetBrains Mono".into(),
                ..Default::default()
            },
        }
    }
}

pub struct EmbeddedTheme {
    name: String,
    theme: Theme,
}

impl EmbeddedTheme {
    pub fn new(name: &str, theme: Theme) -> Self {
        Self {
            name: name.to_string(),
            theme,
        }
    }
}

pub struct ThemeManager {
    embedded_themes: Vec<EmbeddedTheme>,
    pub selected_theme: usize,
}

impl ThemeManager {
    pub fn new(embedded_themes: Vec<EmbeddedTheme>) -> Self {
        if embedded_themes.is_empty() {
            panic!("ThemeManager was initialised with empty vec of themes!");
        }

        Self {
            embedded_themes,
            selected_theme: 0,
        }
    }

    pub fn set_selected_theme(&mut self, name: String) -> Result<(), ()> {
        let pos = self.embedded_themes.iter().position(|emb| emb.name == name);
        if let Some(p) = pos {
            self.selected_theme = p;
            Ok(())
        } else {
            println!(
                "Warining: Tried to set embedded theme but given name doesn't exist: {}",
                name
            );
            Err(())
        }
    }

    pub fn get_theme(&self) -> Theme {
        self.embedded_themes[self.selected_theme].theme.clone()
    }

    pub fn get_selected_theme_name(&self) -> String {
        self.embedded_themes[self.selected_theme].name.clone()
    }

    pub fn get_theme_names(&self) -> Vec<String> {
        self.embedded_themes
            .iter()
            .map(|emb| emb.name.clone())
            .collect()
    }
}
