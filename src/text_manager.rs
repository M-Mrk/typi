//! responsible for creating Texts
//TODO: make it able to read txts from an external path

use crate::text::Text;

fn clean_text(input: &str) -> String {
    let replace_map = [
        // styled apostrophees
        ("’", "'"),
        // dashes
        ("—", "-"),
        // new lines
        ("\r\n", " "),
        ("\n", " "),
        // styled quotes
        ("”", "\""),
        ("“", "\""),
    ];
    let mut output = input.trim().to_string();
    for (v, r) in replace_map {
        output = output.replace(v, r);
    }

    // remove consecutive spaces
    output = output.split_whitespace().collect::<Vec<_>>().join(" "); // remove
    output
}

pub struct EmbeddedText {
    name: String,
    text: String,
}

impl EmbeddedText {
    pub fn new(text_bytes: &[u8], name: &str) -> Self {
        let raw_text = String::from_utf8_lossy(text_bytes);
        Self {
            text: clean_text(&raw_text),
            name: name.to_string(),
        }
    }
}

pub struct TextManager {
    embedded_texts: Vec<EmbeddedText>,
    pub selected_text: usize,

    pub words_per_row: usize,
    pub words_in_window: usize,
}

impl TextManager {
    pub fn new(embedded_texts: Vec<EmbeddedText>) -> Self {
        if embedded_texts.is_empty() {
            panic!("TextManager was initialised with empty vec of themes!");
        }

        Self {
            embedded_texts,
            selected_text: 0,
            words_per_row: 4,
            words_in_window: 25,
        }
    }

    pub fn set_selected_text(&mut self, name: String) -> Result<(), ()> {
        let pos = self.embedded_texts.iter().position(|emb| emb.name == name);
        if let Some(p) = pos {
            self.selected_text = p;
            Ok(())
        } else {
            println!(
                "Warining: Tried to set embedded text but given name doesn't exist: {}",
                name
            );
            Err(())
        }
    }

    fn find_nth_space_pos(text: &str, nth: usize) -> Option<usize> {
        text.char_indices()
            .filter(|&(_, c)| c == ' ')
            .nth(nth)
            .map(|(idx, _)| idx)
    }

    pub fn get_text(&self) -> Text {
        let full_text_window = self.embedded_texts[self.selected_text].text.clone();
        let num_words = full_text_window.split(' ').count() + 1;
        if num_words < self.words_in_window {
            return Text::new(full_text_window, self.words_per_row);
        }

        let max_offset = num_words - self.words_in_window;
        let offset = rand::random_range(0..=max_offset);

        let start_pos = self::TextManager::find_nth_space_pos(&full_text_window, offset).unwrap();
        let left_trimmed_window = full_text_window
            .split_at(start_pos + 1)
            .1
            .trim()
            .to_string();

        let end_pos = TextManager::find_nth_space_pos(
            &left_trimmed_window,
            self.words_in_window.saturating_sub(1),
        )
        .unwrap_or_else(|| &left_trimmed_window.len() - 1);

        let text_window = left_trimmed_window.split_at(end_pos).0.trim().to_string();

        Text::new(text_window, self.words_per_row)
    }

    pub fn get_text_names(&self) -> Vec<String> {
        self.embedded_texts
            .iter()
            .map(|emb| emb.name.clone())
            .collect()
    }

    pub fn get_selected_text_name(&self) -> String {
        self.embedded_texts[self.selected_text].name.clone()
    }
}
