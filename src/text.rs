//! Contains all the runtime data for an attempt

use gpui::KeyDownEvent;
use std::time::Instant;

#[derive(Clone)]
pub struct RowData {
    pub chars: Vec<char>,
    pub cursor_pos: Option<usize>,
    pub error_positions: Option<Vec<usize>>,
}

#[derive(PartialEq)]
enum RowType {
    Past,
    Current(usize),
    Future,
    Empty,
}

#[derive(PartialEq, Clone)]
pub struct TextStats {
    pub time_duration: std::time::Duration,
    pub num_chars: u32,
    pub num_words: u32,
    pub total_errors: u32,
}

impl TextStats {
    fn new(stats_tracker: TextStatsTracker, num_chars: u32, num_words: u32) -> Self {
        if stats_tracker.time_started.is_none() {
            panic!("Time was never started on stats tracker")
        }

        Self {
            time_duration: Instant::now() - stats_tracker.time_started.unwrap(),
            num_chars,
            num_words,
            total_errors: stats_tracker.total_errors,
        }
    }

    /// Calculate the words per minute based on the actual number of words typed
    pub fn get_real_words_per_minute(&self) -> f32 {
        self.num_words as f32 / ((self.time_duration.as_secs_f32()) / 60.0)
    }

    /// Calculate the words per minute based on the ammount of characters typed divided by 5
    pub fn get_words_per_minute(&self) -> f32 {
        let num_words = self.num_chars / 5;
        num_words as f32 / ((self.time_duration.as_secs_f32()) / 60.0)
    }

    pub fn get_accuracy(&self) -> f32 {
        1.0 - (self.total_errors as f32 / self.num_chars as f32)
    }
}

#[derive(Clone)]
struct TextStatsTracker {
    time_started: Option<Instant>,
    total_errors: u32,
}

impl TextStatsTracker {
    fn new() -> Self {
        Self {
            time_started: None,
            total_errors: 0,
        }
    }

    fn set_started(&mut self) {
        if self.time_started.is_none() {
            self.time_started = Some(Instant::now());
        }
    }
}

#[derive(PartialEq)]
pub enum TextState {
    Idle,
    Running,
    Completed(TextStats),
}

pub struct Text {
    rows: Vec<String>,
    row_pos: usize,
    cursor_pos: usize,
    typed_text: Vec<String>,
    state: TextState,

    stats_tracker: TextStatsTracker,
}

impl Text {
    pub fn new(text_window: String, wanted_words_per_row: usize) -> Self {
        let wanted_words_per_row = wanted_words_per_row.max(1);
        let mut rows = Vec::new();

        const TYPICAL_CHARS_PER_WORD: usize = 5;

        let mut row: String = String::new();
        for word in text_window.split(" ") {
            let words_in_row = row.split_whitespace();
            let chars_in_row = words_in_row.clone().map(|word| word.len()).sum::<usize>();
            if words_in_row.count() >= wanted_words_per_row
                || chars_in_row / TYPICAL_CHARS_PER_WORD >= wanted_words_per_row
            {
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
            state: TextState::Idle,

            stats_tracker: TextStatsTracker::new(),
        }
    }

    pub fn finish(&mut self) {
        if self.is_finished() {
            return;
        }
        let typed_text = self.typed_text.concat();
        let num_chars = typed_text.len();
        let num_words = typed_text.split(" ").count();

        self.state = TextState::Completed(TextStats::new(
            self.stats_tracker.clone(),
            num_chars as u32,
            num_words as u32,
        ));
    }

    fn set_started(&mut self) {
        if !matches!(self.state, TextState::Idle) {
            return;
        }

        self.state = TextState::Running;
        self.stats_tracker.set_started();
    }

    pub fn is_started(&self) -> bool {
        matches!(self.state, TextState::Running)
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.state, TextState::Completed(_))
    }

    pub fn get_finished_stats(&self) -> Option<TextStats> {
        match &self.state {
            TextState::Completed(stats) => Some(stats.clone()),
            _ => None,
        }
    }

    fn check_if_error(&self, next: char) -> bool {
        let row: Vec<char> = self.rows[self.row_pos].chars().collect();
        let correct_ch = row.get(self.cursor_pos).unwrap_or(&'*');
        next != *correct_ch
    }

    pub fn add_keypress(&mut self, event: &KeyDownEvent) {
        if self.is_finished() {
            return;
        }

        if event.keystroke.key.as_str() == "backspace" {
            let typed_row = &mut self.typed_text[self.row_pos];
            if !typed_row.is_empty() {
                typed_row.pop();

                if self.row_pos == 0 && typed_row.is_empty() {
                    // Reset status if backspacing on first character in text
                    self.state = TextState::Idle;
                    self.stats_tracker = TextStatsTracker::new();
                }
            } else if self.row_pos != 0 {
                // Backspace was hit at the beginning of a row, so go a back a row
                self.row_pos -= 1;
                self.typed_text[self.row_pos].pop();
                self.cursor_pos = self.typed_text[self.row_pos].len();
                return;
            }
        } else if let Some(ch) = &event.keystroke.key_char {
            self.set_started(); // Only start if typing an actual character

            // Add typed if it was a simple character
            if self.check_if_error(ch.chars().next().unwrap_or(' ')) {
                self.stats_tracker.total_errors += 1;
                println!("errors: {}", self.stats_tracker.total_errors);
            }
            self.typed_text[self.row_pos].push_str(ch);
        }

        let typed_row = &mut self.typed_text[self.row_pos];
        self.cursor_pos = typed_row.len();
        if typed_row.len() == self.rows[self.row_pos].len() {
            // Reached the end of a row
            self.row_pos += 1;

            if self.row_pos == self.rows.len() {
                // Reached the end of the last row and finished the text
                self.finish();
            }

            self.cursor_pos = 0;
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
        let mut chars: Vec<char> = if row_type != RowType::Empty && self.rows.len() > pos {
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
            RowType::Past => Some(chars.len()),
            RowType::Current(p) => Some(p),
            _ => None,
        };
        let error_positions = match row_type {
            RowType::Past => self.get_error_pos(pos),
            RowType::Current(_) => self.get_error_pos(pos),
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
        if self.row_pos == 0 {
            // Put focused row at top when starting
            [
                self.get_row_data(self.row_pos, RowType::Current(self.cursor_pos)),
                self.get_row_data(self.row_pos + 1, RowType::Future),
                self.get_row_data(self.row_pos + 2, RowType::Future),
            ]
        } else if self.row_pos == self.rows.len() - 1 {
            // Keep bottom row empty if typing the last row
            [
                self.get_row_data(self.row_pos - 1, RowType::Past),
                self.get_row_data(self.row_pos, RowType::Current(self.cursor_pos)),
                self.get_row_data(0, RowType::Empty),
            ]
        } else if self.row_pos > self.rows.len() - 1 {
            // Finished and at end
            let last_pos = self.rows.len() - 1;
            [
                self.get_row_data(last_pos.saturating_sub(1), RowType::Past),
                self.get_row_data(last_pos, RowType::Past),
                self.get_row_data(0, RowType::Empty),
            ]
        } else {
            // Otherwise focus the middle row
            [
                self.get_row_data(self.row_pos - 1, RowType::Past),
                self.get_row_data(self.row_pos, RowType::Current(self.cursor_pos)),
                self.get_row_data(self.row_pos + 1, RowType::Future),
            ]
        }
    }
}
