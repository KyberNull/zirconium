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
        let doc = Document::open(FILE_PATH).unwrap_or_else(|_| Document {
            path: FILE_PATH.into(),
            content: String::new(),
            dirty: false,
        });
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

    fn view(&self) -> Element<'_, Message> {
        let top_bar = row![
            text(self.doc.path.display().to_string()).width(Length::Fill),
            text(&self.status),
            button("Save").on_press(Message::Save),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let editor = text_editor(&self.content)
            .on_action(Message::Edit)
            .height(Length::Fill);

        column![top_bar, editor].spacing(8).padding(12).into()
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Zirconium")
        .run()
}
