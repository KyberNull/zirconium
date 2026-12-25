use iced::Subscription;
use iced::keyboard::{self, Key};
use iced::widget::{button, column, row, scrollable, text, text_editor, text_input};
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
    new_note_name: String,
    confirm_delete: Option<PathBuf>,
    renaming: Option<(PathBuf, String)>,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Save,
    SelectFile(PathBuf),
    NewNoteNameChanged(String), // iced uses a controlled input model, text_input widget does not own its own text buffer.
    CreateNote,
    DeleteNote(PathBuf),
    CancelDelete,
    StartRename(PathBuf),
    RenameInputChanged(String),
    ConfirmRename,
    CancelRename,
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
            new_note_name: String::new(),
            confirm_delete: None,
            renaming: None,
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
                self.confirm_delete = None;
                self.renaming = None;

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
            Message::NewNoteNameChanged(name) => {
                self.new_note_name = name;
            }
            Message::CreateNote => match vault::create_note(".", &self.new_note_name) {
                Ok(path) => {
                    self.confirm_delete = None;
                    self.renaming = None;
                    self.files = vault::list_markdown_files(".").unwrap_or_else(|_| Vec::new());
                    self.new_note_name.clear();

                    if self.doc.dirty {
                        self.status =
                            format!("Created {} (save current note to switch)", path.display());
                    } else {
                        match Document::open(&path) {
                            Ok(doc) => {
                                self.content = text_editor::Content::with_text(&doc.content);
                                self.doc = doc;
                                self.status = format!("Created {}", path.display());
                            }
                            Err(err) => {
                                self.status = format!("Failed to open {}: {err}", path.display());
                            }
                        }
                    }
                }
                Err(err) => {
                    self.status = format!("Create failed: {err}");
                }
            },
            Message::CancelDelete => {
                self.confirm_delete = None;
                self.status = "Delete cancelled".to_string();
            }
            Message::DeleteNote(path) => {
                if self.confirm_delete.as_ref() != Some(&path) {
                    self.confirm_delete = Some(path.clone());
                    self.status = format!("Click Confirm? to delete {}", path.display());
                    return;
                }

                self.confirm_delete = None;

                match vault::delete_note(&path) {
                    Ok(()) => {
                        if self.renaming.as_ref().is_some_and(|(p, _)| p == &path) {
                            self.renaming = None;
                        }
                        self.files = vault::list_markdown_files(".").unwrap_or_else(|_| Vec::new());

                        if path == self.doc.path {
                            if let Some(next_path) = self.files.first().cloned() {
                                match Document::open(&next_path) {
                                    Ok(doc) => {
                                        self.content =
                                            text_editor::Content::with_text(&doc.content);
                                        self.doc = doc;
                                        self.status = format!("Deleted {}", path.display());
                                    }
                                    Err(err) => {
                                        self.doc = Document {
                                            path: FILE_PATH.into(),
                                            content: String::new(),
                                            dirty: false,
                                        };
                                        self.content = text_editor::Content::new();
                                        self.status = format!(
                                            "Deleted {}, failed to open {}: {err}",
                                            path.display(),
                                            next_path.display()
                                        );
                                    }
                                }
                            } else {
                                self.doc = Document {
                                    path: FILE_PATH.into(),
                                    content: String::new(),
                                    dirty: false,
                                };
                                self.content = text_editor::Content::new();
                                self.status = format!("Deleted {}", path.display());
                            }
                        } else {
                            self.status = format!("Deleted {}", path.display());
                        }
                    }
                    Err(err) => {
                        self.status = format!("Delete failed: {err}");
                    }
                }
            }
            Message::StartRename(path) => {
                self.confirm_delete = None;
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                self.renaming = Some((path, stem));
            }
            Message::RenameInputChanged(name) => {
                if let Some((_, draft)) = &mut self.renaming {
                    *draft = name;
                }
            }
            Message::CancelRename => {
                self.renaming = None;
            }
            Message::ConfirmRename => {
                let Some((old_path, new_name)) = self.renaming.clone() else {
                    return;
                };

                match vault::rename_note(&old_path, &new_name) {
                    Ok(new_path) => {
                        self.renaming = None;
                        self.files = vault::list_markdown_files(".").unwrap_or_else(|_| Vec::new());

                        if old_path == self.doc.path {
                            self.doc.path = new_path.clone();
                        }

                        self.status =
                            format!("Renamed {} -> {}", old_path.display(), new_path.display());
                    }
                    Err(err) => {
                        self.status = format!("Rename failed: {err}");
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

            let row_content = if let Some((_, draft)) = self
                .renaming
                .as_ref()
                .filter(|(renaming_path, _)| renaming_path == path)
            {
                row![
                    text_input("New name...", draft)
                        .on_input(Message::RenameInputChanged)
                        .on_submit(Message::ConfirmRename),
                    button(text("ok"))
                        .style(button::primary)
                        .on_press(Message::ConfirmRename),
                    button(text("x"))
                        .style(button::text)
                        .on_press(Message::CancelRename),
                ]
            } else if self.confirm_delete.as_ref() == Some(path) {
                row![
                    btn,
                    button(text("Confirm?"))
                        .style(button::danger)
                        .on_press(Message::DeleteNote(path.clone())),
                    button(text("Cancel"))
                        .style(button::text)
                        .on_press(Message::CancelDelete),
                ]
            } else {
                row![
                    btn,
                    button(text("r"))
                        .style(button::text)
                        .on_press(Message::StartRename(path.clone())),
                    button(text("x"))
                        .style(button::text)
                        .on_press(Message::DeleteNote(path.clone())),
                ]
            };

            col.push(row_content.spacing(4).align_y(Alignment::Center))
        });

        let new_note_row = row![
            text_input("New note...", &self.new_note_name)
                .on_input(Message::NewNoteNameChanged)
                .on_submit(Message::CreateNote),
            button("+").on_press(Message::CreateNote),
        ]
        .spacing(4);

        let sidebar = column![new_note_row, scrollable(sidebar_items).height(Length::Fill),]
            .spacing(8)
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
        Key::Character("n") | Key::Character("N") => Some(Message::CreateNote),
        _ => None,
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Zirconium")
        .subscription(App::subscription)
        .run()
}
