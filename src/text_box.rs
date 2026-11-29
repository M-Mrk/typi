use gpui::{Context, Entity, Render, StyledText, TextRun, Window, div, prelude::*, px};
use std::{collections::VecDeque, vec};

use crate::state::AppState;

#[derive(Clone)]
pub struct Row {
    pub app_state: Entity<AppState>,
    pub chars: Vec<char>,
    pub cursor_pos: Option<usize>,
    pub error_positons: Option<Vec<usize>>,
}

impl Render for Row {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);

        let mut runs: Vec<TextRun> = vec![];
        for (idx, char) in self.chars.iter().enumerate() {
            let color = match self.cursor_pos {
                None => state.theme.text_muted,
                Some(pos) => {
                    if idx < pos {
                        state.theme.text
                    } else {
                        state.theme.text_muted
                    }
                }
            };

            // highlight if cursor at this position
            let mut background_color = if let Some(pos) = self.cursor_pos {
                if pos == idx {
                    Some(state.theme.text_highlight)
                } else {
                    None
                }
            } else {
                None
            };

            // highlight if error at this position
            if let Some(error_poss) = &self.error_positons {
                for pos in error_poss {
                    if *pos == idx {
                        background_color = Some(state.theme.text_error);
                    }
                }
            }

            runs.push(TextRun {
                len: char.to_string().len(),
                font: state.theme.text_font.clone(),
                color,
                background_color,
                underline: None,
                strikethrough: None,
            });
        }

        let text: String = self.chars.iter().collect();

        StyledText::new(text).with_runs(runs)
    }
}

pub struct TextBox {
    pub app_state: Entity<AppState>,
    pub rows: VecDeque<Entity<Row>>,
}

impl Render for TextBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let font = state.theme.text_font.clone();

        let screen_width = window.viewport_size().width;
        let mut font_size = screen_width * 0.05;

        // Clamp font size:
        // built-in clamp doesn't work, due to min and max being switched
        let min_size = px(24.0);
        let max_size = px(64.0);
        if font_size < min_size {
            font_size = min_size;
        } else if font_size > max_size {
            font_size = max_size;
        }

        div()
            .font(font)
            .text_size(font_size)
            .flex()
            .flex_col()
            .children(self.rows.clone())
    }
}
