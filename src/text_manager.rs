// PLACEHOLDER IMPLEMENTATION
// real one should be able to read txts from a path

pub struct TextManager {
    text: String,
}

impl TextManager {
    pub fn new() -> Self {
        // let text = "Lorem ipsum dolor sit amet, consetetur sadipscing elitr, sed diam nonumy eirmod tempor invidunt ut labore et dolore magna aliquyam erat, sed diam voluptua. At vero eos et accusam et justo duo dolores et ea rebum. Stet clita kasd gubergren, no sea takimata sanctus est.".to_string();
        let text = "This is a short testing text. Woah this text is so short, but still 3 rows long! Or is it?".to_string();

        Self { text }
    }

    pub fn get_text(&self) -> String {
        self.text.clone()
    }

    pub fn get_short_test_text(&self) -> String {
        "This is a short testing text. Woah this text is so short, but still 3 rows long! Or is it?"
            .to_string()
    }

    pub fn get_long_test_text(&self) -> String {
        "Lorem ipsum dolor sit amet, consetetur sadipscing elitr, sed diam nonumy eirmod tempor invidunt ut labore et dolore magna aliquyam erat, sed diam voluptua. At vero eos et accusam et justo duo dolores et ea rebum. Stet clita kasd gubergren, no sea takimata sanctus est.".to_string()
    }
}
