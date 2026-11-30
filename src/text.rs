use gpui::KeyDownEvent;

#[derive(Clone)]
pub struct RowData {
    pub chars: Vec<char>,
    pub cursor_pos: Option<usize>,
    pub error_positions: Option<Vec<usize>>,
}

#[derive(PartialEq)]
enum RowType {
    PAST,
    CURRENT(usize),
    FUTURE,
    EMPTY,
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

    fn get_row_data(&self, pos: usize, row_type: RowType) -> RowData {
        let mut chars: Vec<char> = if row_type != RowType::EMPTY {
            self.rows[pos].chars().collect()
        } else {
            Vec::new()
        };

        // if replace_spaces {
        //     // Replace spaces with an interpunct / middle dot
        //     chars = chars
        //         .iter()
        //         .map(|ch| if *ch == ' ' { '·' } else { *ch })
        //         .collect();
        // }

        let cursor_pos = match row_type {
            RowType::PAST => Some(chars.len()),
            RowType::CURRENT(p) => Some(p),
            _ => None,
        };
        let error_positions = match row_type {
            RowType::PAST => self.get_error_pos(pos),
            RowType::CURRENT(_) => self.get_error_pos(pos),
            _ => None,
        };

        if let Some(errors) = &error_positions {
            let typed: Vec<char> = self.typed_text[pos].chars().collect();
            for error in errors {
                chars[*error] = typed[*error];
            }
        }

        RowData {
            chars,
            cursor_pos,
            error_positions,
        }
    }

    pub fn get_rows(&self) -> [RowData; 3] {
        // TODO: add checks for short text, which are shorter than 3 rows

        if self.row_pos == 0 {
            // Put focused row at top when starting
            [
                self.get_row_data(self.row_pos, RowType::CURRENT(self.cursor_pos)),
                self.get_row_data(self.row_pos + 1, RowType::FUTURE),
                self.get_row_data(self.row_pos + 2, RowType::FUTURE),
            ]
        } else if self.row_pos == self.rows.len() - 1 {
            // Keep bottom row empty if typing the last row
            [
                self.get_row_data(self.row_pos - 1, RowType::PAST),
                self.get_row_data(self.row_pos, RowType::CURRENT(self.cursor_pos)),
                self.get_row_data(self.row_pos, RowType::EMPTY),
            ]
        } else {
            // Otherwise focus the middle row
            [
                self.get_row_data(self.row_pos - 1, RowType::PAST),
                self.get_row_data(self.row_pos, RowType::CURRENT(self.cursor_pos)),
                self.get_row_data(self.row_pos + 1, RowType::FUTURE),
            ]
        }
    }
}
