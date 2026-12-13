//! UI for displaying the text the user has to type

use std::time::Instant;

use gpui::{
    Context, Entity, Pixels, Render, Size, StyledText, TextRun, Window, div, prelude::*, px,
};

use crate::{state::AppState, text::RowData};

pub struct Row {
    app_state: Entity<AppState>,
    data: RowData,
}

impl Row {
    pub fn new(app_state: Entity<AppState>, data: RowData) -> Self {
        Self { app_state, data }
    }
}

impl Render for Row {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);

        let mut runs: Vec<TextRun> = vec![];
        for (idx, char) in self.data.chars.iter().enumerate() {
            // show whether future or past text
            let color = match self.data.cursor_pos {
                None => state.theme.text_muted,
                Some(pos) => {
                    if idx < pos {
                        state.theme.text
                    } else {
                        state.theme.text_muted
                    }
                }
            };

            // highlight error
            let background_color = if let Some(error_poss) = &self.data.error_positions {
                if error_poss.contains(&idx) {
                    Some(state.theme.text_error)
                } else {
                    None
                }
            } else {
                None
            };

            runs.push(TextRun {
                len: char.to_string().len(),
                font: state.theme.text_font.clone(),
                color,
                background_color,
                underline: None,
                strikethrough: None,
            });
        }

        let text: String = self.data.chars.iter().collect();

        StyledText::new(text).with_runs(runs)
    }
}

struct Cursor {
    app_state: Entity<AppState>,
    last_frame: Instant,
    x_pos: Pixels,
    y_pos: Pixels,
    in_first_row: bool,
    chars_in: usize,
    char_size: Size<Pixels>,
}

impl Cursor {
    pub fn new(app_state: Entity<AppState>) -> Self {
        Self {
            app_state,
            last_frame: Instant::now(),
            x_pos: px(0.0),
            y_pos: px(0.0),
            in_first_row: true,
            chars_in: 0,
            char_size: Size {
                width: px(0.0),
                height: px(0.0),
            },
        }
    }

    fn calc_char_size(
        &self,
        font_size: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Size<Pixels> {
        let font = self.app_state.read(cx).theme.text_font.clone();
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font);
        if let Ok(ad) = text_system.advance(font_id, font_size, 'X') {
            ad
        } else {
            println!("Failed to get font advance for cursor position!");
            panic!("Failed to get font advance for cursor position!");
        }
    }

    pub fn update(
        &mut self,
        font_size: Pixels,
        in_first_row: bool,
        chars_in: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.char_size = self.calc_char_size(font_size, window, cx);
        self.in_first_row = in_first_row;
        self.chars_in = chars_in;
    }
}

impl Render for Cursor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, animations) = {
            let state = self.app_state.read(cx);
            (state.theme.clone(), state.animations)
        };

        // Animation parameters
        const SNAPPING_DISTANCE: Pixels = px(0.5);
        const TIME_OFFSET_SECONDS: f32 = 0.05;

        let should_x = self.chars_in * self.char_size.width;
        let should_y = if self.in_first_row {
            px(0.0)
        } else {
            window.line_height()
        };

        if animations {
            // Manually implement an animation, due to with_animation not being capable of storing the
            // newly calculated position
            let now = Instant::now();

            // .min(0.1) to not snap when user was idling before
            let delta = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
            let t = 1.0 - (-delta / TIME_OFFSET_SECONDS).exp();

            self.last_frame = now;

            // x movement animation
            let last_x = self.x_pos;
            let diff_x = should_x - last_x;
            if diff_x.abs() > SNAPPING_DISTANCE {
                self.x_pos += diff_x * t;
                window.request_animation_frame();
            } else {
                self.x_pos = should_x;
            }

            // y movement animation
            let last_y = self.y_pos;
            let diff_y = should_y - last_y;
            if diff_y.abs() > SNAPPING_DISTANCE {
                self.y_pos += diff_y * t;
                window.request_animation_frame();
            } else {
                self.y_pos = should_y;
            }
        } else {
            // no animation
            self.x_pos = should_x;
            self.y_pos = should_y;
        }

        div()
            .absolute()
            .left(self.x_pos)
            .top(self.y_pos)
            .w(self.char_size.width)
            .h(self.char_size.height)
            .bg(theme.cursor_highlight)
    }
}

pub struct TextBox {
    app_state: Entity<AppState>,
    rows: Vec<Entity<Row>>,
    cursor: Entity<Cursor>,
}

impl TextBox {
    /// Create Row entities from RowData
    fn generate_rows(&self, rows: [RowData; 3], cx: &mut Context<Self>) -> Vec<Entity<Row>> {
        rows.into_iter()
            .map(|data| cx.new(|_cx| Row::new(self.app_state.clone(), data)))
            .collect()
    }

    pub fn new(app_state: Entity<AppState>, rows: [RowData; 3], cx: &mut Context<Self>) -> Self {
        let rows = rows
            .into_iter()
            .map(|data| cx.new(|_cx| Row::new(app_state.clone(), data)))
            .collect();
        let cursor = cx.new(|_cx| Cursor::new(app_state.clone()));

        Self {
            app_state,
            rows,
            cursor,
        }
    }

    pub fn update_rows(&mut self, rows: [RowData; 3], cx: &mut Context<Self>) {
        self.rows = self.generate_rows(rows, cx);
    }

    /// Retuns the currently used RowData
    fn get_row_datas(&self, cx: &Context<Self>) -> [RowData; 3] {
        [
            self.rows[0].read(cx).data.clone(),
            self.rows[1].read(cx).data.clone(),
            self.rows[2].read(cx).data.clone(),
        ]
    }
}

impl Render for TextBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let font = state.theme.text_font.clone();

        let screen_width = window.viewport_size().width;
        let min_size = px(24.0);
        let max_size = px(64.0);
        let font_size = (screen_width * 0.05).clamp(min_size, max_size);

        let row_data = self.get_row_datas(cx);
        let in_first_row = row_data[0].cursor_pos.unwrap_or(0) < row_data[0].chars.len();
        let focuse_row_idx = if in_first_row { 0 } else { 1 };
        let chars_in = row_data[focuse_row_idx].cursor_pos.unwrap_or(0);

        self.cursor.update(cx, |cur, cx| {
            cur.update(font_size, in_first_row, chars_in, window, cx);
        });

        div()
            .font(font)
            .text_size(font_size)
            .flex()
            .flex_col()
            .cursor_text()
            .child(self.cursor.clone())
            .children(self.rows.clone())
    }
}
