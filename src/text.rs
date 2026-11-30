use gpui::KeyDownEvent;

#[derive(Clone)]
pub struct RowData {
    pub chars: Vec<char>,
    pub cursor_pos: Option<usize>,
    pub error_positons: Option<Vec<usize>>,
}

#[derive(Clone)]
pub struct TextState {
    rows: Vec<String>,
    row_pos: usize,
    cursor_pos: usize,
    typed_text: Vec<String>,
    finished: bool,
}

impl TextState {
    pub fn new(text_window: String, wanted_chars_per_row: usize) -> Self {
        let mut rows = Vec::new();

        let mut row: String = String::new();
        for word in text_window.split(" ") {
            if row.len() + word.len() > wanted_chars_per_row {
                rows.push(row);
                row = String::new();
            }
            row += word;
            row += " "
        }
        row.pop(); // Remove trailing space
        rows.push(row);

        let num_rows = rows.len();
        Self {
            rows,
            row_pos: 0,
            cursor_pos: 0,
            typed_text: vec![String::new(); num_rows],
            finished: false,
        }
    }

    pub fn add_keypress(&mut self, event: &KeyDownEvent) {
        let typed_row = &mut self.typed_text[self.row_pos];

        if event.keystroke.key.as_str() == "backspace" {
            if !typed_row.is_empty() {
                typed_row.pop();
            } else if self.row_pos != 0 {
                // Backspace was hit at the beginning of a row, so go a back a row
                self.row_pos -= 1;
                self.typed_text[self.row_pos].pop();
                self.cursor_pos = self.typed_text[self.row_pos].len();
                return;
            }
        } else if let Some(ch) = &event.keystroke.key_char {
            // Add typed if it was a simple character
            typed_row.push_str(ch);
        }

        self.cursor_pos = typed_row.len();
        if typed_row.len() == self.rows[self.row_pos].len() {
            // Reached the end of a row
            self.cursor_pos = 0;
            self.row_pos += 1;

            if self.row_pos == self.rows.len() {
                // Reached the end of the last row and finished the text
                self.finished = true;
                todo!("Finished text!")
            }
        }
    }

    fn get_error_pos(&self, row_pos: usize) -> Option<Vec<usize>> {
        let actual: Vec<char> = self.rows[row_pos].chars().collect();
        let typed: Vec<char> = self.typed_text[row_pos].chars().collect();

        let mut errors = Vec::new();
        for idx in 0..actual.len() {
            if idx >= typed.len() {
                // Text wasn't typed until here yet
                break;
            }
            if actual[idx] != typed[idx] {
                errors.push(idx);
            }
        }

        if !errors.is_empty() {
            Some(errors)
        } else {
            None
        }
    }

    pub fn get_rows(&self) -> [RowData; 3] {
        // TODO: add checks for short text, which are shorter than 3 rows

        if self.row_pos == 0 {
            // Put focused row at top when starting
            [
                RowData {
                    chars: self.rows[self.row_pos].chars().collect(),
                    cursor_pos: Some(self.cursor_pos),
                    error_positons: self.get_error_pos(self.row_pos),
                },
                RowData {
                    chars: self.rows[self.row_pos + 1].chars().collect(),
                    cursor_pos: None,
                    error_positons: None,
                },
                RowData {
                    chars: self.rows[self.row_pos + 2].chars().collect(),
                    cursor_pos: None,
                    error_positons: None,
                },
            ]
        } else if self.row_pos == self.rows.len() - 1 {
            // Keep bottom row empty if typing the last row
            [
                RowData {
                    chars: self.rows[self.row_pos - 1].chars().collect(),
                    cursor_pos: Some(self.rows[self.row_pos - 1].len()),
                    error_positons: self.get_error_pos(self.row_pos - 1),
                },
                RowData {
                    chars: self.rows[self.row_pos].chars().collect(),
                    cursor_pos: Some(self.cursor_pos),
                    error_positons: self.get_error_pos(self.row_pos),
                },
                RowData {
                    chars: vec![],
                    cursor_pos: None,
                    error_positons: None,
                },
            ]
        } else {
            // Otherwise focus the middle row
            [
                RowData {
                    chars: self.rows[self.row_pos - 1].chars().collect(),
                    cursor_pos: Some(self.rows[self.row_pos - 1].len()),
                    error_positons: self.get_error_pos(self.row_pos - 1),
                },
                RowData {
                    chars: self.rows[self.row_pos].chars().collect(),
                    cursor_pos: Some(self.cursor_pos),
                    error_positons: self.get_error_pos(self.row_pos),
                },
                RowData {
                    chars: self.rows[self.row_pos + 1].chars().collect(),
                    cursor_pos: None,
                    error_positons: None,
                },
            ]
        }
    }
}
