mod theme;

use iced::font::{self, Font, Weight};
use iced::keyboard::{self, Key};
use iced::widget::{
    button, column, container, row, scrollable, stack, text, text_editor, text_input,
};
use iced::{Alignment, Element, Length, Padding, Subscription};
use std::path::{Path, PathBuf};
use vault::Document;

// Point this to a real file that already exists on your machine
const FILE_PATH: &str = "test.md";
const RIBBON_WIDTH: f32 = 44.0;
const LEFT_SIDEBAR_WIDTH: f32 = 260.0;
const RIGHT_SIDEBAR_WIDTH: f32 = 300.0;
const TAB_BAR_HEIGHT: f32 = 40.0;
const VIEW_HEADER_HEIGHT: f32 = 38.0;
const EDITOR_MAX_WIDTH: f32 = 700.0;

struct App {
    doc: Document,
    content: text_editor::Content,
    status: String,
    files: Vec<PathBuf>,
    open_tabs: Vec<PathBuf>,
    new_note_name: String,
    confirm_delete: Option<PathBuf>,
    renaming: Option<(PathBuf, String)>,
    left_sidebar_open: bool,
    right_sidebar_open: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Save,
    SelectFile(PathBuf),
    CloseTab(PathBuf),
    NewNoteNameChanged(String),
    CreateNote,
    DeleteNote(PathBuf),
    CancelDelete,
    StartRename(PathBuf),
    RenameInputChanged(String),
    ConfirmRename,
    CancelRename,
    ToggleLeftSidebar,
    ToggleRightSidebar,
}

impl App {
    fn new() -> Self {
        let files = vault::list_markdown_files(".").unwrap_or_default();
        let initial_path = if Path::new(FILE_PATH).exists() {
            PathBuf::from(FILE_PATH)
        } else {
            files
                .first()
                .cloned()
                .unwrap_or_else(|| PathBuf::from(FILE_PATH))
        };

        let doc = Document::open(&initial_path).unwrap_or_else(|_| Document {
            path: initial_path.clone(),
            content: String::new(),
            dirty: false,
        });
        let content = text_editor::Content::with_text(&doc.content);
        let status = "Loaded".to_string();

        let mut open_tabs: Vec<PathBuf> = files.iter().take(5).cloned().collect();
        if !open_tabs.contains(&doc.path) {
            open_tabs.push(doc.path.clone());
        }

        Self {
            doc,
            content,
            status,
            files,
            open_tabs,
            new_note_name: String::new(),
            confirm_delete: None,
            renaming: None,
            left_sidebar_open: false,
            right_sidebar_open: true,
        }
    }

    fn ensure_tab(&mut self, path: &Path) {
        if !self.open_tabs.iter().any(|p| p == path) {
            self.open_tabs.push(path.to_path_buf());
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

                if path == self.doc.path {
                    return;
                }

                if self.doc.dirty {
                    self.status = "Unsaved changes — save before switching".to_string();
                    return;
                }

                match Document::open(&path) {
                    Ok(doc) => {
                        self.content = text_editor::Content::with_text(&doc.content);
                        self.ensure_tab(&doc.path);
                        self.doc = doc;
                        self.status = format!("Opened {}", path.display());
                    }
                    Err(err) => {
                        self.status = format!("Failed to open {}: {err}", path.display());
                    }
                }
            }
            Message::CloseTab(path) => {
                if path == self.doc.path && self.doc.dirty {
                    self.status = "Unsaved changes — save before closing".to_string();
                    return;
                }

                let Some(idx) = self.open_tabs.iter().position(|p| p == &path) else {
                    return;
                };
                self.open_tabs.remove(idx);

                if path == self.doc.path {
                    let next = self
                        .open_tabs
                        .get(idx)
                        .or_else(|| self.open_tabs.last())
                        .cloned();

                    if let Some(next_path) = next {
                        if let Ok(doc) = Document::open(&next_path) {
                            self.content = text_editor::Content::with_text(&doc.content);
                            self.doc = doc;
                            self.status = format!("Opened {}", next_path.display());
                        }
                    } else {
                        self.doc = Document {
                            path: FILE_PATH.into(),
                            content: String::new(),
                            dirty: false,
                        };
                        self.content = text_editor::Content::new();
                        self.status = "No open notes".to_string();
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
                    self.files = vault::list_markdown_files(".").unwrap_or_default();
                    self.new_note_name.clear();
                    self.ensure_tab(&path);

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
                    self.status = format!("Click Del? to delete {}", path.display());
                    return;
                }

                self.confirm_delete = None;

                match vault::delete_note(&path) {
                    Ok(()) => {
                        if self.renaming.as_ref().is_some_and(|(p, _)| p == &path) {
                            self.renaming = None;
                        }
                        self.files = vault::list_markdown_files(".").unwrap_or_default();
                        self.open_tabs.retain(|p| p != &path);

                        if path == self.doc.path {
                            if let Some(next_path) = self
                                .open_tabs
                                .first()
                                .or_else(|| self.files.first())
                                .cloned()
                            {
                                match Document::open(&next_path) {
                                    Ok(doc) => {
                                        self.content =
                                            text_editor::Content::with_text(&doc.content);
                                        self.ensure_tab(&doc.path);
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
                let stem = note_stem(&path);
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

                        if new_path == old_path {
                            return;
                        }

                        self.files = vault::list_markdown_files(".").unwrap_or_default();
                        for tab in &mut self.open_tabs {
                            if tab == &old_path {
                                *tab = new_path.clone();
                            }
                        }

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
            Message::ToggleLeftSidebar => {
                self.left_sidebar_open = !self.left_sidebar_open;
            }
            Message::ToggleRightSidebar => {
                self.right_sidebar_open = !self.right_sidebar_open;
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let ui_font = Font::with_name("Inter");
        let ui_bold = Font {
            family: font::Family::Name("Inter"),
            weight: Weight::Bold,
            ..Font::DEFAULT
        };

        let mut root = row![self.view_ribbon(ui_font), v_divider(),];

        if self.left_sidebar_open {
            root = root.push(self.view_left_sidebar(ui_font)).push(v_divider());
        }

        root = root.push(self.view_main_pane(ui_font, ui_bold));

        if self.right_sidebar_open {
            root = root
                .push(v_divider())
                .push(self.view_right_sidebar(ui_font));
        }

        root.width(Length::Fill).height(Length::Fill).into()
    }

    fn view_ribbon(&self, ui_font: Font) -> Element<'_, Message> {
        let ribbon_icon = |glyph: &'static str, msg: Message| {
            button(
                text(glyph)
                    .font(ui_font)
                    .size(16)
                    .center()
                    .width(Length::Fill),
            )
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding([4, 0])
            .style(theme::ribbon_btn)
            .on_press(msg)
        };

        container(
            column![
                ribbon_icon("▤", Message::ToggleLeftSidebar),
                ribbon_icon("+", Message::CreateNote),
                ribbon_icon("≡", Message::ToggleRightSidebar),
                container(text("")).height(Length::Fill),
                ribbon_icon("↓", Message::Save),
            ]
            .spacing(6)
            .padding(Padding {
                top: 8.0,
                right: 4.0,
                bottom: 12.0,
                left: 4.0,
            })
            .align_x(Alignment::Center)
            .height(Length::Fill),
        )
        .width(Length::Fixed(RIBBON_WIDTH))
        .height(Length::Fill)
        .style(theme::ribbon_container)
        .into()
    }

    fn view_left_sidebar(&self, ui_font: Font) -> Element<'_, Message> {
        let sidebar_header = container(
            row![
                container(
                    text("Files")
                        .font(ui_font)
                        .size(13)
                        .color(theme::TEXT_NORMAL),
                )
                .padding([4, 10])
                .style(|_theme| container::Style {
                    background: Some(theme::BG_ACTIVE.into()),
                    border: iced::border::rounded(6),
                    ..Default::default()
                }),
                container(text("")).width(Length::Fill),
                button(text("+").font(ui_font).size(15))
                    .padding([2, 7])
                    .style(theme::icon_btn(false))
                    .on_press(Message::CreateNote),
            ]
            .padding([0, 8])
            .align_y(Alignment::Center)
            .height(Length::Fixed(TAB_BAR_HEIGHT)),
        )
        .width(Length::Fill)
        .style(theme::sidebar_container);

        let new_note_input = text_input("New note...", &self.new_note_name)
            .font(ui_font)
            .size(13)
            .padding([6, 10])
            .style(theme::obsidian_input)
            .on_input(Message::NewNoteNameChanged)
            .on_submit(Message::CreateNote);

        let sidebar_items = self.files.iter().fold(column![].spacing(2), |col, path| {
            let is_active = path == &self.doc.path;
            let is_renaming = self
                .renaming
                .as_ref()
                .filter(|(renaming_path, _)| renaming_path == path);
            let is_confirm_delete = self.confirm_delete.as_ref() == Some(path);

            let stem = note_stem(path);
            let label = if is_active && self.doc.dirty {
                format!("{stem} •")
            } else {
                stem
            };

            let file_btn = button(
                text(label)
                    .font(ui_font)
                    .size(13)
                    .wrapping(text::Wrapping::None),
            )
            .width(Length::Fill)
            .padding([5, 10])
            .style(theme::nav_item(is_active))
            .on_press(Message::SelectFile(path.clone()));

            let row_content = if let Some((_, draft)) = is_renaming {
                row![
                    text_input("Rename...", draft)
                        .font(ui_font)
                        .size(13)
                        .padding([5, 8])
                        .style(theme::obsidian_input)
                        .on_input(Message::RenameInputChanged)
                        .on_submit(Message::ConfirmRename),
                    button(text("ok").font(ui_font).size(11))
                        .padding([3, 6])
                        .style(theme::quiet_btn)
                        .on_press(Message::ConfirmRename),
                    button(text("×").font(ui_font).size(13))
                        .padding([2, 5])
                        .style(theme::icon_btn(false))
                        .on_press(Message::CancelRename),
                ]
            } else if is_confirm_delete {
                row![
                    file_btn,
                    button(text("Del?").font(ui_font).size(11))
                        .padding([3, 6])
                        .style(theme::danger_btn)
                        .on_press(Message::DeleteNote(path.clone())),
                    button(text("×").font(ui_font).size(13))
                        .padding([2, 5])
                        .style(theme::icon_btn(false))
                        .on_press(Message::CancelDelete),
                ]
            } else if is_active {
                row![
                    file_btn,
                    button(text("r").font(ui_font).size(11))
                        .padding([3, 5])
                        .style(theme::icon_btn(false))
                        .on_press(Message::StartRename(path.clone())),
                    button(text("×").font(ui_font).size(13))
                        .padding([2, 5])
                        .style(theme::icon_btn(true))
                        .on_press(Message::DeleteNote(path.clone())),
                ]
            } else {
                row![file_btn]
            };

            col.push(row_content.spacing(2).align_y(Alignment::Center))
        });

        container(
            column![
                sidebar_header,
                h_divider(),
                column![
                    new_note_input,
                    scrollable(sidebar_items)
                        .style(theme::obsidian_scrollable)
                        .height(Length::Fill),
                ]
                .spacing(8)
                .padding([8, 10])
                .height(Length::Fill),
            ]
            .height(Length::Fill),
        )
        .width(Length::Fixed(LEFT_SIDEBAR_WIDTH))
        .height(Length::Fill)
        .style(theme::sidebar_container)
        .into()
    }

    fn view_main_pane(&self, ui_font: Font, ui_bold: Font) -> Element<'_, Message> {
        let active_stem = note_stem(&self.doc.path);

        // --- Tab bar (40px, #282828, active tab rises from bottom with 10px top radius) ---
        let mut tabs_row = row![].align_y(Alignment::End).height(Length::Fill);

        for (i, path) in self.open_tabs.iter().enumerate() {
            let is_active = path == &self.doc.path;
            let stem = truncate_label(&note_stem(path), 24);
            let title = if is_active && self.doc.dirty {
                format!("{stem} •")
            } else {
                stem
            };

            if is_active {
                let tab_inner = row![
                    text(title)
                        .font(ui_font)
                        .size(13)
                        .color(theme::TEXT_MUTED)
                        .wrapping(text::Wrapping::None)
                        .width(Length::Fill),
                    button(text("×").font(ui_font).size(13))
                        .padding([1, 5])
                        .style(theme::icon_btn(false))
                        .on_press(Message::CloseTab(path.clone())),
                ]
                .spacing(6)
                .padding([0, 8])
                .align_y(Alignment::Center)
                .height(Length::Fill);

                let active_tab = container(tab_inner)
                    .width(Length::Fixed(200.0))
                    .height(Length::Fixed(34.0))
                    .style(theme::active_tab_container);

                tabs_row = tabs_row.push(active_tab);
            } else {
                if i > 0 && self.open_tabs.get(i - 1) != Some(&self.doc.path) {
                    tabs_row = tabs_row.push(
                        container(text(""))
                            .width(Length::Fixed(1.0))
                            .height(Length::Fixed(18.0))
                            .style(theme::tab_divider),
                    );
                }

                let inactive_tab = button(
                    text(title)
                        .font(ui_font)
                        .size(13)
                        .wrapping(text::Wrapping::None),
                )
                .padding([7, 14])
                .style(theme::inactive_tab_btn)
                .on_press(Message::SelectFile(path.clone()));

                tabs_row = tabs_row.push(
                    container(inactive_tab)
                        .height(Length::Fixed(34.0))
                        .align_y(Alignment::Center),
                );
            }
        }

        tabs_row = tabs_row.push(
            container(
                button(text("+").font(ui_font).size(16))
                    .padding([2, 8])
                    .style(theme::icon_btn(false))
                    .on_press(Message::CreateNote),
            )
            .height(Length::Fixed(34.0))
            .align_y(Alignment::Center),
        );

        let tab_bar = container(
            row![
                container(tabs_row)
                    .padding([0, 8])
                    .width(Length::Fill)
                    .height(Length::Fill),
                container(
                    button(text("▯").font(ui_font).size(15))
                        .padding([3, 8])
                        .style(theme::icon_btn(false))
                        .on_press(Message::ToggleRightSidebar),
                )
                .padding([0, 8])
                .align_y(Alignment::Center),
            ]
            .height(Length::Fixed(TAB_BAR_HEIGHT))
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .style(theme::tab_bar_container);

        // --- View header (38px, #1C1C1C) ---
        let view_header = container(
            row![
                text("←").font(ui_font).size(14).color(theme::TEXT_FAINT),
                text("→").font(ui_font).size(14).color(theme::TEXT_FAINT),
                text(active_stem.clone())
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_MUTED)
                    .width(Length::Fill),
                button(
                    text(if self.doc.dirty { "Save •" } else { "Save" })
                        .font(ui_font)
                        .size(12),
                )
                .padding([4, 8])
                .style(theme::quiet_btn)
                .on_press(Message::Save),
            ]
            .spacing(10)
            .padding([0, 16])
            .align_y(Alignment::Center)
            .height(Length::Fixed(VIEW_HEADER_HEIGHT)),
        )
        .width(Length::Fill)
        .style(theme::view_header_container);

        // --- Editor area (centered 700px column + inline bold title) ---
        let inline_title = text(active_stem)
            .font(ui_bold)
            .size(26)
            .color(theme::TEXT_NORMAL);

        let editor = text_editor(&self.content)
            .on_action(Message::Edit)
            .style(theme::flat_editor)
            .font(ui_font)
            .size(16)
            .line_height(1.5)
            .padding(0)
            .height(Length::Fill);

        let editor_column = container(
            column![inline_title, editor]
                .spacing(18)
                .padding(Padding {
                    top: 24.0,
                    right: 32.0,
                    bottom: 32.0,
                    left: 32.0,
                })
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .max_width(EDITOR_MAX_WIDTH)
        .width(Length::Fill)
        .height(Length::Fill);

        let editor_backdrop = container(editor_column)
            .center_x(Length::Fill)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::editor_backdrop);

        // --- Floating bottom-right status pill (Obsidian-style) ---
        let status_pill = container(
            row![
                text(&self.status)
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_MUTED),
                text(format!("{} files", self.files.len()))
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .padding([4, 12])
        .height(Length::Fixed(27.0))
        .align_y(Alignment::Center)
        .style(theme::status_pill_container);

        let pill_overlay = container(status_pill)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::End);

        let editor_with_status = stack![editor_backdrop, pill_overlay]
            .width(Length::Fill)
            .height(Length::Fill);

        column![tab_bar, h_divider(), view_header, editor_with_status]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_right_sidebar(&self, ui_font: Font) -> Element<'_, Message> {
        let right_header = container(
            row![
                button(text("⇄").font(ui_font).size(14))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(false)),
                button(text("↗").font(ui_font).size(14))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(false)),
                button(text("#").font(ui_font).size(14))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(false)),
                button(text("≡").font(ui_font).size(15))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(true)),
                container(text("")).width(Length::Fill),
                button(text("×").font(ui_font).size(14))
                    .padding([2, 8])
                    .style(theme::icon_btn(false))
                    .on_press(Message::ToggleRightSidebar),
            ]
            .spacing(4)
            .padding([0, 8])
            .align_y(Alignment::Center)
            .height(Length::Fixed(TAB_BAR_HEIGHT)),
        )
        .width(Length::Fill)
        .style(theme::sidebar_container);

        let text_buf = self.content.text();
        let headings = parse_headings(&text_buf);

        let outline_content: Element<'_, Message> = if headings.is_empty() {
            container(
                text("No headings found.")
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_FAINT),
            )
            .padding([12, 16])
            .into()
        } else {
            let list = headings
                .into_iter()
                .fold(column![].spacing(2), |col, (level, title)| {
                    let indent = f32::from(level.saturating_sub(1)) * 16.0;
                    let item = button(text(title).font(ui_font).size(13))
                        .width(Length::Fill)
                        .padding(Padding {
                            top: 4.0,
                            right: 8.0,
                            bottom: 4.0,
                            left: 8.0 + indent,
                        })
                        .style(theme::outline_item);
                    col.push(item)
                });

            scrollable(container(list).padding(Padding {
                top: 8.0,
                right: 12.0,
                bottom: 32.0,
                left: 12.0,
            }))
            .style(theme::obsidian_scrollable)
            .height(Length::Fill)
            .into()
        };

        container(column![right_header, h_divider(), outline_content].height(Length::Fill))
            .width(Length::Fixed(RIGHT_SIDEBAR_WIDTH))
            .height(Length::Fill)
            .style(theme::sidebar_container)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(handle_key)
    }
}

fn note_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("?")
        .to_string()
}

fn truncate_label(label: &str, max_chars: usize) -> String {
    if label.chars().count() <= max_chars {
        return label.to_string();
    }
    let truncated: String = label.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{truncated}…")
}

fn parse_headings(markdown: &str) -> Vec<(u8, String)> {
    let mut headings = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) {
            let rest = &trimmed[hashes..];
            if let Some(stripped) = rest.strip_prefix(' ') {
                let title = stripped.trim();
                if !title.is_empty() {
                    headings.push((hashes as u8, title.to_string()));
                }
            }
        }
    }
    headings
}

fn v_divider<'a>() -> Element<'a, Message> {
    container(text(""))
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(theme::divider)
        .into()
}

fn h_divider<'a>() -> Element<'a, Message> {
    container(text(""))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(theme::divider)
        .into()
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
        Key::Character("b") | Key::Character("B") => Some(Message::ToggleLeftSidebar),
        _ => None,
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Zirconium")
        .theme(|_state: &App| theme::app_theme())
        .subscription(App::subscription)
        .run()
}
