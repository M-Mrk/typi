//TODO: make it able to read txts from an external path

use crate::text::Text;

fn clean_text(input: &str) -> String {
    let replace_map = [("’", "'"), ("—", "-"), ("\r\n", " "), ("\n", " ")];
    let mut output = input.trim().to_string();
    for (v, r) in replace_map {
        output = output.replace(v, r);
    }
    output
}

pub struct EmbeddedText {
    text: String,
    name: String,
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
    selected_text: usize,

    pub chars_per_row: usize,
}

impl TextManager {
    pub fn new(embedded_texts: Vec<EmbeddedText>) -> Self {
        Self {
            embedded_texts,
            selected_text: 0,
            chars_per_row: 30,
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

    pub fn get_text(&self) -> Text {
        let text_window = self.embedded_texts[self.selected_text].text.clone();
        Text::new(text_window, self.chars_per_row)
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
