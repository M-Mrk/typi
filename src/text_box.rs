use gpui::{Context, Entity, Render, StyledText, TextRun, Window, div, prelude::*};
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                font: window.text_style().font(),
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
    pub rows: VecDeque<Row>,
}

impl Render for TextBox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let render_rows: Vec<Entity<Row>> = self
            .rows
            .iter()
            .map(|row| cx.new(|_cx| row.clone()))
            .collect();
        div().flex().flex_col().children(render_rows)
    }
}
