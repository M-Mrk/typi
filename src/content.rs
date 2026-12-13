//! registers and paritally contains all the embedded stuff (texts, themes, etc)

use std::borrow::Cow;

use gpui::{App, hsla, rgb};

use crate::{
    text_manager::EmbeddedText,
    theme::{EmbeddedTheme, Theme},
};

/// Returns a list of all the embedded texts
pub fn get_embedded_texts() -> Vec<EmbeddedText> {
    // NOTE: When adding new embedded texts append to this vec to register them!
    vec![
        EmbeddedText::new(
            include_bytes!("../assets/texts/the-war-of-worlds.txt"),
            "The War of Worlds",
        ),
        EmbeddedText::new(
            include_bytes!("../assets/texts/lorem-ipsum.txt"),
            "Lorem Ipsum",
        ),
        EmbeddedText::new(
            include_bytes!("../assets/texts/cheese.txt"),
            "I want to cheese",
        ),
    ]
}

/// Returns a list of all the embedded themes
pub fn get_embedded_themes() -> Vec<EmbeddedTheme> {
    // NOTE: When adding new embedded themes append to this vec to register them!
    vec![
        EmbeddedTheme::new(
            "Default",
            Theme {
                ..Default::default()
            },
        ),
        EmbeddedTheme::new(
            "Light",
            Theme {
                background: hsla(0.0833, 0.20, 0.96, 1.0),
                menu_bgr: hsla(0.0833, 0.15, 0.91, 1.0),

                primary: hsla(0.7444, 0.85, 0.62, 1.0),

                text: hsla(0.6111, 0.25, 0.16, 1.0),
                text_muted: hsla(0.5972, 0.12, 0.45, 1.0),
                text_error: hsla(0.0000, 0.75, 0.50, 0.85),

                cursor_highlight: hsla(0.7444, 0.85, 0.50, 0.15),

                ..Default::default()
            },
        ),
        EmbeddedTheme::new(
            "Gruvbox Dark",
            Theme {
                background: rgb(0x282828).into(),
                menu_bgr: rgb(0x3c3836).into(),

                primary: rgb(0xfe8019).into(),

                text: rgb(0xebdbb2).into(),
                text_muted: rgb(0xa89984).into(),
                text_error: rgb(0xfb4934).into(),

                cursor_highlight: rgb(0x504946).into(),

                ..Default::default()
            },
        ),
    ]
}

pub fn load_embedded_fonts(cx: &mut App) {
    // NOTE: When adding new embedded fonts add them here!
    let fonts = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/SpaceMono-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/SpaceMono-Bold.ttf").as_slice()),
    ];

    cx.text_system()
        .add_fonts(fonts)
        .expect("Failed to load embedded fonts!");
}
