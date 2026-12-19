use iced::widget::{button, column, row, text, text_editor};
use iced::{Alignment, Element, Length};
use vault::Document;

// Point this to a real file that already exists on your machine
const FILE_PATH: &str = "test.md";

struct App {
    doc: Document,
    content: text_editor::Content,
    status: String,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Save,
}

impl App {
    fn new() -> Self {
        let doc = Document::open(FILE_PATH).expect("failed to open initial file");
        let content = text_editor::Content::with_text(&doc.content);
        let status = "Loaded".to_string();

        Self {
            doc,
            content,
            status,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Edit(action) => {
                let is_edit = action.is_edit();
                self.content.perform(action);

                if is_edit {
                    self.doc.dirty = true;
                    self.status = "Unsaved".to_string();
                }
            }
            Message::Save => {
                self.doc.content = self.content.text();

                match self.doc.save() {
                    Ok(()) => {
                        self.status = "Saved".to_string();
                    }
                    Err(err) => {
                        self.status = format!("Save failed: {err}");
                    }
                }
            }
        }
    }
}
