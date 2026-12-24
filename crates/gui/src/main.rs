use iced::Subscription;
use iced::keyboard::{self, Key};
use iced::widget::{button, column, row, scrollable, text, text_editor};
use iced::{Alignment, Element, Length};
use std::path::PathBuf;
use vault::Document;

// Point this to a real file that already exists on your machine
const FILE_PATH: &str = "test.md";

struct App {
    doc: Document,
    content: text_editor::Content,
    status: String,
    files: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Save,
    SelectFile(PathBuf),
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
        let files = vault::list_markdown_files(".").unwrap_or_else(|_| Vec::new());

        Self {
            doc,
            content,
            status,
            files,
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
            Message::SelectFile(path) => {
                if self.doc.dirty {
                    self.status = "Unsaved changes — save before switching".to_string();
                    return;
                }

                match Document::open(&path) {
                    Ok(doc) => {
                        self.content = text_editor::Content::with_text(&doc.content);
                        self.doc = doc;
                        self.status = format!("Opened {}", path.display());
                    }
                    Err(err) => {
                        self.status = format!("Failed to open {}: {err}", path.display());
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar_items = self.files.iter().fold(column![].spacing(4), |col, path| {
            let is_active = path == &self.doc.path;
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");

            let label = if is_active && self.doc.dirty {
                format!("{name} *")
            } else {
                name.to_string()
            };

            let btn = button(text(label))
                .width(Length::Fill)
                .on_press(Message::SelectFile(path.clone()));

            let btn = if is_active {
                btn.style(button::primary)
            } else {
                btn.style(button::text)
            };

            col.push(btn)
        });

        let sidebar = scrollable(sidebar_items)
            .width(Length::Fixed(200.0))
            .height(Length::Fill);

        let title = if self.doc.dirty {
            format!("{} *", self.doc.path.display())
        } else {
            self.doc.path.display().to_string()
        };

        let top_bar = row![
            text(title).width(Length::Fill),
            text(&self.status),
            button("Save").on_press(Message::Save),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let editor = text_editor(&self.content)
            .on_action(Message::Edit)
            .height(Length::Fill);

        let editor_pane = column![top_bar, editor]
            .spacing(8)
            .width(Length::Fill)
            .height(Length::Fill);

        row![sidebar, editor_pane]
            .spacing(12)
            .padding(12)
            .height(Length::Fill)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(handle_key)
    }
}

// Handle keyboard shortcuts
fn handle_key(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };

    if !modifiers.command() {
        return None;
    }

    match key.as_ref() {
        Key::Character("s") | Key::Character("S") => Some(Message::Save),
        _ => None,
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Zirconium")
        .subscription(App::subscription)
        .run()
}
