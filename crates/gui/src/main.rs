mod parse;
mod theme;

use iced::font::{self, Font, Weight};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{
    button, column, container, row, scrollable, stack, text, text_editor, text_input,
};
use iced::{Alignment, Element, Length, Padding, Subscription};
use parse::MdBlock;
use std::path::{Path, PathBuf};
use vault::Document;

// Default note fallback when no vault files exist yet.
const FILE_PATH: &str = "test.md";
const RIBBON_WIDTH: f32 = 44.0;
const LEFT_SIDEBAR_WIDTH: f32 = 260.0;
const RIGHT_SIDEBAR_WIDTH: f32 = 300.0;
const TAB_BAR_HEIGHT: f32 = 40.0;
const VIEW_HEADER_HEIGHT: f32 = 38.0;
const EDITOR_MAX_WIDTH: f32 = 700.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeftTab {
    Files,
    Search,
    Bookmarks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RightTab {
    Backlinks,
    OutgoingLinks,
    Tags,
    Outline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    Editor,
    Appearance,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modal {
    QuickSwitcher,
    CommandPalette,
    Settings(SettingsSection),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Edit,
    Reading,
}

struct Settings {
    show_ribbon: bool,
    show_inline_title: bool,
    show_properties: bool,
    readable_line_length: bool,
    editor_font_size: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_ribbon: true,
            show_inline_title: true,
            show_properties: true,
            readable_line_length: true,
            editor_font_size: 16,
        }
    }
}

struct App {
    doc: Document,
    content: text_editor::Content,
    status: String,
    files: Vec<PathBuf>,
    open_tabs: Vec<PathBuf>,
    history: Vec<PathBuf>,
    history_index: usize,
    bookmarks: Vec<PathBuf>,
    note_tags: Vec<String>,
    new_tag_input: String,
    properties_expanded: bool,
    new_note_name: String,
    confirm_delete: Option<PathBuf>,
    renaming: Option<(PathBuf, String)>,
    left_sidebar_open: bool,
    left_tab: LeftTab,
    right_sidebar_open: bool,
    right_tab: RightTab,
    view_mode: ViewMode,
    sort_ascending: bool,
    search_query: String,
    search_match_case: bool,
    outline_filter: String,
    backlinks_linked_expanded: bool,
    backlinks_unlinked_expanded: bool,
    modal: Option<Modal>,
    modal_query: String,
    settings: Settings,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Save,
    SelectFile(PathBuf),
    OpenWikilink(String),
    CloseTab(PathBuf),
    HistoryBack,
    HistoryForward,
    NewNoteNameChanged(String),
    CreateNote,
    DeleteNote(PathBuf),
    CancelDelete,
    StartRename(PathBuf),
    RenameInputChanged(String),
    ConfirmRename,
    CancelRename,
    ToggleLeftSidebar,
    SetLeftTab(LeftTab),
    ToggleRightSidebar,
    SetRightTab(RightTab),
    ToggleViewMode,
    ToggleSortOrder,
    SearchQueryChanged(String),
    ToggleSearchMatchCase,
    OutlineFilterChanged(String),
    ToggleBookmark(PathBuf),
    TogglePropertiesExpanded,
    NewTagInputChanged(String),
    AddTag,
    RemoveTag(String),
    ToggleBacklinksLinked,
    ToggleBacklinksUnlinked,
    OpenModal(Modal),
    CloseModal,
    ModalQueryChanged(String),
    SetSettingsSection(SettingsSection),
    ToggleShowRibbon,
    ToggleShowInlineTitle,
    ToggleShowProperties,
    ToggleReadableLineLength,
    DecreaseFontSize,
    IncreaseFontSize,
    NoOp,
}

#[derive(Clone)]
struct CommandEntry {
    label: &'static str,
    shortcut: &'static str,
    message: Message,
}

fn command_entries() -> [CommandEntry; 9] {
    [
        CommandEntry {
            label: "Quick switcher: Open note",
            shortcut: "Ctrl+O",
            message: Message::OpenModal(Modal::QuickSwitcher),
        },
        CommandEntry {
            label: "Toggle reading view",
            shortcut: "Ctrl+E",
            message: Message::ToggleViewMode,
        },
        CommandEntry {
            label: "Toggle left sidebar",
            shortcut: "Ctrl+B",
            message: Message::ToggleLeftSidebar,
        },
        CommandEntry {
            label: "Toggle right sidebar",
            shortcut: "",
            message: Message::ToggleRightSidebar,
        },
        CommandEntry {
            label: "Save current note",
            shortcut: "Ctrl+S",
            message: Message::Save,
        },
        CommandEntry {
            label: "Create new note",
            shortcut: "Ctrl+N",
            message: Message::CreateNote,
        },
        CommandEntry {
            label: "Toggle properties",
            shortcut: "",
            message: Message::ToggleShowProperties,
        },
        CommandEntry {
            label: "Toggle inline title",
            shortcut: "",
            message: Message::ToggleShowInlineTitle,
        },
        CommandEntry {
            label: "Open settings",
            shortcut: "Ctrl+,",
            message: Message::OpenModal(Modal::Settings(SettingsSection::Editor)),
        },
    ]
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

        let mut open_tabs: Vec<PathBuf> = files.iter().take(5).cloned().collect();
        if !open_tabs.contains(&doc.path) {
            open_tabs.push(doc.path.clone());
        }

        let history = vec![doc.path.clone()];

        Self {
            doc,
            content,
            status: "Loaded".to_string(),
            files,
            open_tabs,
            history,
            history_index: 0,
            bookmarks: Vec::new(),
            note_tags: Vec::new(),
            new_tag_input: String::new(),
            properties_expanded: true,
            new_note_name: String::new(),
            confirm_delete: None,
            renaming: None,
            left_sidebar_open: false,
            left_tab: LeftTab::Files,
            right_sidebar_open: true,
            right_tab: RightTab::Outline,
            view_mode: ViewMode::Edit,
            sort_ascending: true,
            search_query: String::new(),
            search_match_case: false,
            outline_filter: String::new(),
            backlinks_linked_expanded: true,
            backlinks_unlinked_expanded: false,
            modal: None,
            modal_query: String::new(),
            settings: Settings::default(),
        }
    }

    fn ensure_tab(&mut self, path: &Path) {
        if !self.open_tabs.iter().any(|p| p == path) {
            self.open_tabs.push(path.to_path_buf());
        }
    }

    fn open_path(&mut self, path: PathBuf, record_history: bool) {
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
                if record_history {
                    if self.history_index + 1 < self.history.len() {
                        self.history.truncate(self.history_index + 1);
                    }
                    self.history.push(doc.path.clone());
                    self.history_index = self.history.len() - 1;
                }
                self.doc = doc;
                self.status = format!("Opened {}", path.display());
            }
            Err(err) => {
                self.status = format!("Failed to open {}: {err}", path.display());
            }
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
                self.modal = None;
                self.modal_query.clear();
                self.open_path(path, true);
            }
            Message::OpenWikilink(target) => {
                let matched = self.files.iter().find(|p| {
                    note_stem(p).eq_ignore_ascii_case(&target)
                        || p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.eq_ignore_ascii_case(&target))
                });
                if let Some(path) = matched.cloned() {
                    self.open_path(path, true);
                } else {
                    self.status = format!("Unresolved link: [[{target}]] (backend hookup pending)");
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
            Message::HistoryBack => {
                if self.history_index > 0 {
                    let target_idx = self.history_index - 1;
                    let target = self.history[target_idx].clone();
                    if !self.doc.dirty {
                        self.history_index = target_idx;
                    }
                    self.open_path(target, false);
                }
            }
            Message::HistoryForward => {
                if self.history_index + 1 < self.history.len() {
                    let target_idx = self.history_index + 1;
                    let target = self.history[target_idx].clone();
                    if !self.doc.dirty {
                        self.history_index = target_idx;
                    }
                    self.open_path(target, false);
                }
            }
            Message::NewNoteNameChanged(name) => {
                self.new_note_name = name;
            }
            Message::CreateNote => {
                self.modal = None;
                self.modal_query.clear();
                match vault::create_note(".", &self.new_note_name) {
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
                            self.open_path(path, true);
                        }
                    }
                    Err(err) => {
                        self.status = format!("Create failed: {err}");
                    }
                }
            }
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
                        self.bookmarks.retain(|p| p != &path);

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
                        for bm in &mut self.bookmarks {
                            if bm == &old_path {
                                *bm = new_path.clone();
                            }
                        }
                        for hist in &mut self.history {
                            if hist == &old_path {
                                *hist = new_path.clone();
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
            Message::SetLeftTab(tab) => {
                self.left_tab = tab;
                self.left_sidebar_open = true;
            }
            Message::ToggleRightSidebar => {
                self.right_sidebar_open = !self.right_sidebar_open;
            }
            Message::SetRightTab(tab) => {
                self.right_tab = tab;
                self.right_sidebar_open = true;
            }
            Message::ToggleViewMode => {
                self.view_mode = match self.view_mode {
                    ViewMode::Edit => ViewMode::Reading,
                    ViewMode::Reading => ViewMode::Edit,
                };
            }
            Message::ToggleSortOrder => {
                self.sort_ascending = !self.sort_ascending;
            }
            Message::SearchQueryChanged(query) => {
                self.search_query = query;
            }
            Message::ToggleSearchMatchCase => {
                self.search_match_case = !self.search_match_case;
            }
            Message::OutlineFilterChanged(filter) => {
                self.outline_filter = filter;
            }
            Message::ToggleBookmark(path) => {
                if let Some(pos) = self.bookmarks.iter().position(|p| p == &path) {
                    self.bookmarks.remove(pos);
                    self.status = format!("Removed bookmark: {}", note_stem(&path));
                } else {
                    self.bookmarks.push(path.clone());
                    self.status = format!("Bookmarked: {}", note_stem(&path));
                }
            }
            Message::TogglePropertiesExpanded => {
                self.properties_expanded = !self.properties_expanded;
            }
            Message::NewTagInputChanged(val) => {
                self.new_tag_input = val;
            }
            Message::AddTag => {
                let tag = self.new_tag_input.trim().trim_start_matches('#');
                if !tag.is_empty() && !self.note_tags.iter().any(|t| t == tag) {
                    self.note_tags.push(tag.to_string());
                }
                self.new_tag_input.clear();
            }
            Message::RemoveTag(tag) => {
                self.note_tags.retain(|t| t != &tag);
            }
            Message::ToggleBacklinksLinked => {
                self.backlinks_linked_expanded = !self.backlinks_linked_expanded;
            }
            Message::ToggleBacklinksUnlinked => {
                self.backlinks_unlinked_expanded = !self.backlinks_unlinked_expanded;
            }
            Message::OpenModal(modal) => {
                self.modal = Some(modal);
                self.modal_query.clear();
            }
            Message::CloseModal => {
                self.modal = None;
                self.modal_query.clear();
            }
            Message::ModalQueryChanged(query) => {
                self.modal_query = query;
            }
            Message::SetSettingsSection(section) => {
                self.modal = Some(Modal::Settings(section));
            }
            Message::ToggleShowRibbon => {
                self.settings.show_ribbon = !self.settings.show_ribbon;
            }
            Message::ToggleShowInlineTitle => {
                self.settings.show_inline_title = !self.settings.show_inline_title;
            }
            Message::ToggleShowProperties => {
                self.settings.show_properties = !self.settings.show_properties;
            }
            Message::ToggleReadableLineLength => {
                self.settings.readable_line_length = !self.settings.readable_line_length;
            }
            Message::DecreaseFontSize => {
                self.settings.editor_font_size =
                    self.settings.editor_font_size.saturating_sub(1).max(12);
            }
            Message::IncreaseFontSize => {
                self.settings.editor_font_size =
                    self.settings.editor_font_size.saturating_add(1).min(24);
            }
            Message::NoOp => {}
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let ui_font = Font::with_name("Inter");
        let ui_bold = Font {
            family: font::Family::Name("Inter"),
            weight: Weight::Bold,
            ..Font::DEFAULT
        };
        let mono_font = Font::with_name("JetBrains Mono");

        let mut root = row![];

        if self.settings.show_ribbon {
            root = root.push(self.view_ribbon(ui_font)).push(v_divider());
        }

        if self.left_sidebar_open {
            root = root.push(self.view_left_sidebar(ui_font)).push(v_divider());
        }

        root = root.push(self.view_main_pane(ui_font, ui_bold, mono_font));

        if self.right_sidebar_open {
            root = root
                .push(v_divider())
                .push(self.view_right_sidebar(ui_font));
        }

        let workspace: Element<'_, Message> = root.width(Length::Fill).height(Length::Fill).into();

        if let Some(modal) = self.modal {
            let overlay = self.view_modal(modal, ui_font, ui_bold);
            stack![workspace, overlay]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            workspace
        }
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
                ribbon_icon("⌕", Message::OpenModal(Modal::QuickSwitcher)),
                ribbon_icon("⌘", Message::OpenModal(Modal::CommandPalette)),
                ribbon_icon("+", Message::CreateNote),
                ribbon_icon("≡", Message::ToggleRightSidebar),
                container(text("")).height(Length::Fill),
                ribbon_icon("↓", Message::Save),
                ribbon_icon(
                    "⚙",
                    Message::OpenModal(Modal::Settings(SettingsSection::Editor))
                ),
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
                button(text("Files").font(ui_font).size(12))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(self.left_tab == LeftTab::Files))
                    .on_press(Message::SetLeftTab(LeftTab::Files)),
                button(text("Search").font(ui_font).size(12))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(self.left_tab == LeftTab::Search))
                    .on_press(Message::SetLeftTab(LeftTab::Search)),
                button(text("★").font(ui_font).size(13))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(self.left_tab == LeftTab::Bookmarks))
                    .on_press(Message::SetLeftTab(LeftTab::Bookmarks)),
                container(text("")).width(Length::Fill),
                button(text("×").font(ui_font).size(14))
                    .padding([2, 6])
                    .style(theme::icon_btn(false))
                    .on_press(Message::ToggleLeftSidebar),
            ]
            .spacing(2)
            .padding([0, 8])
            .align_y(Alignment::Center)
            .height(Length::Fixed(TAB_BAR_HEIGHT)),
        )
        .width(Length::Fill)
        .style(theme::sidebar_container);

        let body: Element<'_, Message> = match self.left_tab {
            LeftTab::Files => self.view_files_tab(ui_font),
            LeftTab::Search => self.view_search_tab(ui_font),
            LeftTab::Bookmarks => self.view_bookmarks_tab(ui_font),
        };

        container(column![sidebar_header, h_divider(), body].height(Length::Fill))
            .width(Length::Fixed(LEFT_SIDEBAR_WIDTH))
            .height(Length::Fill)
            .style(theme::sidebar_container)
            .into()
    }

    fn view_files_tab(&self, ui_font: Font) -> Element<'_, Message> {
        let toolbar = row![
            text_input("New note...", &self.new_note_name)
                .font(ui_font)
                .size(13)
                .padding([6, 10])
                .style(theme::obsidian_input)
                .on_input(Message::NewNoteNameChanged)
                .on_submit(Message::CreateNote),
            button(
                text(if self.sort_ascending { "↑" } else { "↓" })
                    .font(ui_font)
                    .size(13)
            )
            .padding([5, 7])
            .style(theme::icon_btn(false))
            .on_press(Message::ToggleSortOrder),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        let mut ordered_files: Vec<&PathBuf> = self.files.iter().collect();
        if !self.sort_ascending {
            ordered_files.reverse();
        }

        let sidebar_items = ordered_files
            .into_iter()
            .fold(column![].spacing(2), |col, path| {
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

        column![
            toolbar,
            scrollable(sidebar_items)
                .style(theme::obsidian_scrollable)
                .height(Length::Fill),
        ]
        .spacing(8)
        .padding([8, 10])
        .height(Length::Fill)
        .into()
    }

    fn view_search_tab(&self, ui_font: Font) -> Element<'_, Message> {
        let search_bar = row![
            text_input("Search notes...", &self.search_query)
                .font(ui_font)
                .size(13)
                .padding([6, 10])
                .style(theme::obsidian_input)
                .on_input(Message::SearchQueryChanged),
            button(text("Aa").font(ui_font).size(12))
                .padding([5, 7])
                .style(theme::sidebar_tab_btn(self.search_match_case))
                .on_press(Message::ToggleSearchMatchCase),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        let results: Element<'_, Message> = if self.search_query.trim().is_empty() {
            text("Type to search file names & active note. Full vault index hooks up to backend.")
                .font(ui_font)
                .size(12)
                .color(theme::TEXT_FAINT)
                .into()
        } else {
            let needle = if self.search_match_case {
                self.search_query.clone()
            } else {
                self.search_query.to_lowercase()
            };

            let mut list = column![].spacing(4);
            let mut found = 0usize;

            for path in &self.files {
                let stem = note_stem(path);
                let hay = if self.search_match_case {
                    stem.clone()
                } else {
                    stem.to_lowercase()
                };
                if hay.contains(&needle) {
                    found += 1;
                    list = list.push(
                        button(text(stem).font(ui_font).size(13))
                            .width(Length::Fill)
                            .padding([5, 10])
                            .style(theme::outline_item)
                            .on_press(Message::SelectFile(path.clone())),
                    );
                }
            }

            let buf = self.content.text();
            for line in buf.lines() {
                let hay = if self.search_match_case {
                    line.to_string()
                } else {
                    line.to_lowercase()
                };
                if hay.contains(&needle) {
                    found += 1;
                    list = list.push(
                        container(
                            text(truncate_label(line.trim(), 34))
                                .font(ui_font)
                                .size(12)
                                .color(theme::TEXT_MUTED),
                        )
                        .padding([4, 10]),
                    );
                }
            }

            if found == 0 {
                text("No matches found.")
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_FAINT)
                    .into()
            } else {
                scrollable(list)
                    .style(theme::obsidian_scrollable)
                    .height(Length::Fill)
                    .into()
            }
        };

        column![search_bar, results]
            .spacing(10)
            .padding([8, 10])
            .height(Length::Fill)
            .into()
    }

    fn view_bookmarks_tab(&self, ui_font: Font) -> Element<'_, Message> {
        if self.bookmarks.is_empty() {
            return container(
                text("No bookmarks yet. Click ★ in the note header to bookmark the current note.")
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
            )
            .padding([12, 14])
            .height(Length::Fill)
            .into();
        }

        let list = self
            .bookmarks
            .iter()
            .fold(column![].spacing(2), |col, path| {
                col.push(
                    row![
                        button(text(note_stem(path)).font(ui_font).size(13))
                            .width(Length::Fill)
                            .padding([5, 10])
                            .style(theme::nav_item(path == &self.doc.path))
                            .on_press(Message::SelectFile(path.clone())),
                        button(text("×").font(ui_font).size(13))
                            .padding([2, 6])
                            .style(theme::icon_btn(false))
                            .on_press(Message::ToggleBookmark(path.clone())),
                    ]
                    .align_y(Alignment::Center),
                )
            });

        scrollable(container(list).padding([8, 10]))
            .style(theme::obsidian_scrollable)
            .height(Length::Fill)
            .into()
    }

    fn view_main_pane(
        &self,
        ui_font: Font,
        ui_bold: Font,
        mono_font: Font,
    ) -> Element<'_, Message> {
        let active_stem = note_stem(&self.doc.path);
        let is_bookmarked = self.bookmarks.contains(&self.doc.path);

        // --- Tab bar (40px, #282828, active tab merges into #1C1C1C below) ---
        let mut tabs_row = row![].align_y(Alignment::End).height(Length::Fill);

        if !self.left_sidebar_open {
            tabs_row = tabs_row.push(
                container(
                    button(text("▯").font(ui_font).size(15))
                        .padding([3, 7])
                        .style(theme::icon_btn(false))
                        .on_press(Message::ToggleLeftSidebar),
                )
                .height(Length::Fixed(34.0))
                .align_y(Alignment::Center),
            );
        }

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

                tabs_row = tabs_row.push(
                    container(tab_inner)
                        .width(Length::Fixed(200.0))
                        .height(Length::Fixed(34.0))
                        .style(theme::active_tab_container),
                );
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
        let can_back = self.history_index > 0;
        let can_forward = self.history_index + 1 < self.history.len();

        let back_btn = button(text("←").font(ui_font).size(14))
            .padding([2, 6])
            .style(theme::icon_btn(false))
            .on_press_maybe(can_back.then_some(Message::HistoryBack));

        let forward_btn = button(text("→").font(ui_font).size(14))
            .padding([2, 6])
            .style(theme::icon_btn(false))
            .on_press_maybe(can_forward.then_some(Message::HistoryForward));

        let view_mode_label = match self.view_mode {
            ViewMode::Edit => "Reading",
            ViewMode::Reading => "Editing",
        };

        let view_header = container(
            row![
                back_btn,
                forward_btn,
                text(active_stem.clone())
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_MUTED)
                    .width(Length::Fill),
                button(
                    text(if is_bookmarked { "★" } else { "☆" })
                        .font(ui_font)
                        .size(14)
                )
                .padding([3, 6])
                .style(theme::icon_btn(false))
                .on_press(Message::ToggleBookmark(self.doc.path.clone())),
                button(text(view_mode_label).font(ui_font).size(12))
                    .padding([4, 8])
                    .style(theme::quiet_btn)
                    .on_press(Message::ToggleViewMode),
                button(
                    text(if self.doc.dirty { "Save •" } else { "Save" })
                        .font(ui_font)
                        .size(12),
                )
                .padding([4, 8])
                .style(theme::quiet_btn)
                .on_press(Message::Save),
            ]
            .spacing(6)
            .padding([0, 14])
            .align_y(Alignment::Center)
            .height(Length::Fixed(VIEW_HEADER_HEIGHT)),
        )
        .width(Length::Fill)
        .style(theme::view_header_container);

        // --- Editor column content ---
        let mut content_col = column![]
            .spacing(14)
            .width(Length::Fill)
            .height(Length::Fill);

        if self.settings.show_inline_title {
            content_col = content_col.push(
                text(active_stem)
                    .font(ui_bold)
                    .size(26)
                    .color(theme::TEXT_NORMAL),
            );
        }

        if self.settings.show_properties {
            content_col = content_col.push(self.view_properties_panel(ui_font));
        }

        let body_widget: Element<'_, Message> = match self.view_mode {
            ViewMode::Edit => text_editor(&self.content)
                .on_action(Message::Edit)
                .style(theme::flat_editor)
                .font(ui_font)
                .size(f32::from(self.settings.editor_font_size))
                .line_height(1.5)
                .padding(0)
                .height(Length::Fill)
                .into(),
            ViewMode::Reading => self.view_reading_mode(ui_font, ui_bold, mono_font),
        };

        content_col = content_col.push(body_widget);

        let padded_col = container(content_col.padding(Padding {
            top: 24.0,
            right: 32.0,
            bottom: 36.0,
            left: 32.0,
        }))
        .width(Length::Fill)
        .height(Length::Fill);

        let editor_column = if self.settings.readable_line_length {
            padded_col.max_width(EDITOR_MAX_WIDTH)
        } else {
            padded_col
        };

        let editor_backdrop = container(editor_column)
            .center_x(Length::Fill)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::editor_backdrop);

        // --- Floating bottom-right status pill ---
        let words = parse::word_count(&self.content.text());
        let status_pill = container(
            row![
                text(&self.status)
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_MUTED),
                text(format!("{words} words"))
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
                text("0 backlinks")
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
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

    fn view_properties_panel(&self, ui_font: Font) -> Element<'_, Message> {
        let header = button(
            text(if self.properties_expanded {
                "Properties"
            } else {
                "▸ Properties"
            })
            .font(ui_font)
            .size(13)
            .color(theme::TEXT_MUTED),
        )
        .padding([2, 0])
        .style(theme::quiet_btn)
        .on_press(Message::TogglePropertiesExpanded);

        if !self.properties_expanded {
            return header.into();
        }

        let chips_row = self.note_tags.iter().fold(row![].spacing(6), |r, tag| {
            r.push(
                container(
                    row![
                        text(tag.clone())
                            .font(ui_font)
                            .size(12)
                            .color(theme::ACCENT_TEXT),
                        button(text("×").font(ui_font).size(11))
                            .padding([0, 2])
                            .style(theme::chip_remove_btn)
                            .on_press(Message::RemoveTag(tag.clone())),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([2, 8])
                .style(theme::tag_pill_container),
            )
        });

        let tags_row = row![
            text("tags")
                .font(ui_font)
                .size(13)
                .color(theme::TEXT_MUTED)
                .width(Length::Fixed(90.0)),
            chips_row,
            text_input("+ Add tag...", &self.new_tag_input)
                .font(ui_font)
                .size(12)
                .padding([3, 8])
                .width(Length::Fixed(130.0))
                .style(theme::obsidian_input)
                .on_input(Message::NewTagInputChanged)
                .on_submit(Message::AddTag),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        column![header, tags_row]
            .spacing(8)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 6.0,
                left: 0.0,
            })
            .into()
    }

    fn view_reading_mode(
        &self,
        ui_font: Font,
        ui_bold: Font,
        mono_font: Font,
    ) -> Element<'_, Message> {
        let base_size = f32::from(self.settings.editor_font_size);
        let blocks = parse::parse_markdown_blocks(&self.content.text());

        let content = blocks
            .into_iter()
            .fold(column![].spacing(10), |col, block| match block {
                MdBlock::Heading { level, text: h } => {
                    let size = match level {
                        1 => base_size * 1.45,
                        2 => base_size * 1.28,
                        3 => base_size * 1.15,
                        _ => base_size * 1.05,
                    };
                    col.push(text(h).font(ui_bold).size(size).color(theme::TEXT_NORMAL))
                }
                MdBlock::Paragraph(p) => col.push(
                    text(p)
                        .font(ui_font)
                        .size(base_size)
                        .color(theme::TEXT_NORMAL),
                ),
                MdBlock::BulletItem(item) => col.push(
                    row![
                        text("•")
                            .font(ui_font)
                            .size(base_size)
                            .color(theme::TEXT_FAINT),
                        text(item)
                            .font(ui_font)
                            .size(base_size)
                            .color(theme::TEXT_NORMAL),
                    ]
                    .spacing(10),
                ),
                MdBlock::OrderedItem { number, text: item } => col.push(
                    row![
                        text(format!("{number}."))
                            .font(ui_font)
                            .size(base_size)
                            .color(theme::TEXT_FAINT),
                        text(item)
                            .font(ui_font)
                            .size(base_size)
                            .color(theme::TEXT_NORMAL),
                    ]
                    .spacing(8),
                ),
                MdBlock::Quote(q) => col.push(
                    row![
                        container(text(""))
                            .width(Length::Fixed(3.0))
                            .height(Length::Fixed(base_size * 1.5))
                            .style(theme::quote_bar),
                        text(q)
                            .font(ui_font)
                            .size(base_size)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                ),
                MdBlock::CodeBlock(code) => col.push(
                    container(
                        text(code)
                            .font(mono_font)
                            .size(base_size - 2.0)
                            .color(theme::TEXT_NORMAL),
                    )
                    .width(Length::Fill)
                    .padding([10, 14])
                    .style(theme::code_block_container),
                ),
                MdBlock::Divider => col.push(h_divider()),
            });

        scrollable(content)
            .style(theme::obsidian_scrollable)
            .height(Length::Fill)
            .into()
    }

    fn view_right_sidebar(&self, ui_font: Font) -> Element<'_, Message> {
        let right_header = container(
            row![
                button(text("⇄").font(ui_font).size(14))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(
                        self.right_tab == RightTab::Backlinks
                    ))
                    .on_press(Message::SetRightTab(RightTab::Backlinks)),
                button(text("↗").font(ui_font).size(14))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(
                        self.right_tab == RightTab::OutgoingLinks
                    ))
                    .on_press(Message::SetRightTab(RightTab::OutgoingLinks)),
                button(text("#").font(ui_font).size(14))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(self.right_tab == RightTab::Tags))
                    .on_press(Message::SetRightTab(RightTab::Tags)),
                button(text("≡").font(ui_font).size(15))
                    .padding([4, 8])
                    .style(theme::sidebar_tab_btn(self.right_tab == RightTab::Outline))
                    .on_press(Message::SetRightTab(RightTab::Outline)),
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

        let body: Element<'_, Message> = match self.right_tab {
            RightTab::Backlinks => self.view_backlinks_tab(ui_font),
            RightTab::OutgoingLinks => self.view_outgoing_links_tab(ui_font),
            RightTab::Tags => self.view_tags_tab(ui_font),
            RightTab::Outline => self.view_outline_tab(ui_font),
        };

        container(column![right_header, h_divider(), body].height(Length::Fill))
            .width(Length::Fixed(RIGHT_SIDEBAR_WIDTH))
            .height(Length::Fill)
            .style(theme::sidebar_container)
            .into()
    }

    fn view_backlinks_tab(&self, ui_font: Font) -> Element<'_, Message> {
        let linked_hdr = button(
            text(if self.backlinks_linked_expanded {
                "▾ Linked mentions   0"
            } else {
                "▸ Linked mentions   0"
            })
            .font(ui_font)
            .size(13),
        )
        .width(Length::Fill)
        .padding([4, 8])
        .style(theme::outline_item)
        .on_press(Message::ToggleBacklinksLinked);

        let unlinked_hdr = button(
            text(if self.backlinks_unlinked_expanded {
                "▾ Unlinked mentions   0"
            } else {
                "▸ Unlinked mentions   0"
            })
            .font(ui_font)
            .size(13),
        )
        .width(Length::Fill)
        .padding([4, 8])
        .style(theme::outline_item)
        .on_press(Message::ToggleBacklinksUnlinked);

        let mut col = column![linked_hdr].spacing(4).padding([8, 12]);
        if self.backlinks_linked_expanded {
            col = col.push(
                container(
                    text("No backlinks found (backend index hookup pending).")
                        .font(ui_font)
                        .size(12)
                        .color(theme::TEXT_FAINT),
                )
                .padding([2, 16]),
            );
        }
        col = col.push(unlinked_hdr);
        if self.backlinks_unlinked_expanded {
            col = col.push(
                container(
                    text("No unlinked mentions found.")
                        .font(ui_font)
                        .size(12)
                        .color(theme::TEXT_FAINT),
                )
                .padding([2, 16]),
            );
        }

        col.height(Length::Fill).into()
    }

    fn view_outgoing_links_tab(&self, ui_font: Font) -> Element<'_, Message> {
        let links = parse::parse_wikilinks(&self.content.text());
        if links.is_empty() {
            return container(
                text("No outgoing [[wikilinks]] in this note.")
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
            )
            .padding([12, 16])
            .height(Length::Fill)
            .into();
        }

        let list = links.into_iter().fold(column![].spacing(2), |col, target| {
            col.push(
                button(
                    text(format!("↗ {target}"))
                        .font(ui_font)
                        .size(13)
                        .color(theme::ACCENT_TEXT),
                )
                .width(Length::Fill)
                .padding([4, 10])
                .style(theme::outline_item)
                .on_press(Message::OpenWikilink(target)),
            )
        });

        scrollable(container(list).padding([8, 12]))
            .style(theme::obsidian_scrollable)
            .height(Length::Fill)
            .into()
    }

    fn view_tags_tab(&self, ui_font: Font) -> Element<'_, Message> {
        let mut tags = parse::parse_inline_tags(&self.content.text());
        for prop_tag in &self.note_tags {
            if let Some((_, count)) = tags.iter_mut().find(|(t, _)| t == prop_tag) {
                *count += 1;
            } else {
                tags.push((prop_tag.clone(), 1));
            }
        }

        if tags.is_empty() {
            return container(
                text("No tags found in this note.")
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
            )
            .padding([12, 16])
            .height(Length::Fill)
            .into();
        }

        let list = tags
            .into_iter()
            .fold(column![].spacing(2), |col, (tag, count)| {
                col.push(
                    container(
                        row![
                            text(format!("#{tag}"))
                                .font(ui_font)
                                .size(13)
                                .color(theme::TEXT_MUTED)
                                .width(Length::Fill),
                            text(count.to_string())
                                .font(ui_font)
                                .size(12)
                                .color(theme::TEXT_FAINT),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([4, 10]),
                )
            });

        scrollable(container(list).padding([8, 12]))
            .style(theme::obsidian_scrollable)
            .height(Length::Fill)
            .into()
    }

    fn view_outline_tab(&self, ui_font: Font) -> Element<'_, Message> {
        let filter_input = container(
            text_input("Filter headings...", &self.outline_filter)
                .font(ui_font)
                .size(12)
                .padding([5, 8])
                .style(theme::obsidian_input)
                .on_input(Message::OutlineFilterChanged),
        )
        .padding([8, 12]);

        let filter_lc = self.outline_filter.trim().to_lowercase();
        let headings: Vec<_> = parse::parse_headings(&self.content.text())
            .into_iter()
            .filter(|h| filter_lc.is_empty() || h.title.to_lowercase().contains(&filter_lc))
            .collect();

        let outline_list: Element<'_, Message> = if headings.is_empty() {
            container(
                text("No headings found.")
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_FAINT),
            )
            .padding([6, 16])
            .into()
        } else {
            let list = headings
                .into_iter()
                .fold(column![].spacing(2), |col, heading| {
                    let indent = f32::from(heading.level.saturating_sub(1)) * 16.0;
                    col.push(
                        button(text(heading.title).font(ui_font).size(13))
                            .width(Length::Fill)
                            .padding(Padding {
                                top: 4.0,
                                right: 8.0,
                                bottom: 4.0,
                                left: 8.0 + indent,
                            })
                            .style(theme::outline_item),
                    )
                });

            scrollable(container(list).padding(Padding {
                top: 2.0,
                right: 12.0,
                bottom: 32.0,
                left: 12.0,
            }))
            .style(theme::obsidian_scrollable)
            .height(Length::Fill)
            .into()
        };

        column![filter_input, outline_list]
            .height(Length::Fill)
            .into()
    }

    fn view_modal(&self, modal: Modal, ui_font: Font, ui_bold: Font) -> Element<'_, Message> {
        let card: Element<'_, Message> = match modal {
            Modal::QuickSwitcher => self.view_quick_switcher(ui_font),
            Modal::CommandPalette => self.view_command_palette(ui_font),
            Modal::Settings(section) => self.view_settings_modal(section, ui_font, ui_bold),
        };

        container(container(card).style(theme::modal_card).padding(16))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding {
                top: 84.0,
                right: 24.0,
                bottom: 24.0,
                left: 24.0,
            })
            .style(theme::modal_backdrop)
            .into()
    }

    fn view_quick_switcher(&self, ui_font: Font) -> Element<'_, Message> {
        let query_lc = self.modal_query.trim().to_lowercase();
        let matches: Vec<&PathBuf> = self
            .files
            .iter()
            .filter(|p| query_lc.is_empty() || note_stem(p).to_lowercase().contains(&query_lc))
            .collect();

        let header = row![
            text_input("Find or create a note...", &self.modal_query)
                .font(ui_font)
                .size(14)
                .padding([8, 12])
                .style(theme::obsidian_input)
                .on_input(Message::ModalQueryChanged)
                .on_submit(
                    matches
                        .first()
                        .map(|p| Message::SelectFile((*p).clone()))
                        .unwrap_or(Message::NoOp)
                ),
            button(text("×").font(ui_font).size(15))
                .padding([4, 8])
                .style(theme::icon_btn(false))
                .on_press(Message::CloseModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let list: Element<'_, Message> = if matches.is_empty() {
            container(
                text("No matching notes.")
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_FAINT),
            )
            .padding([10, 12])
            .into()
        } else {
            let items = matches.into_iter().fold(column![].spacing(2), |col, path| {
                col.push(
                    button(text(note_stem(path)).font(ui_font).size(13))
                        .width(Length::Fill)
                        .padding([7, 12])
                        .style(theme::nav_item(path == &self.doc.path))
                        .on_press(Message::SelectFile(path.clone())),
                )
            });
            scrollable(items)
                .height(Length::Fixed(240.0))
                .style(theme::obsidian_scrollable)
                .into()
        };

        column![header, h_divider(), list]
            .spacing(10)
            .width(Length::Fixed(520.0))
            .into()
    }

    fn view_command_palette(&self, ui_font: Font) -> Element<'_, Message> {
        let query_lc = self.modal_query.trim().to_lowercase();
        let commands: Vec<CommandEntry> = command_entries()
            .into_iter()
            .filter(|cmd| query_lc.is_empty() || cmd.label.to_lowercase().contains(&query_lc))
            .collect();

        let header = row![
            text_input("Type a command...", &self.modal_query)
                .font(ui_font)
                .size(14)
                .padding([8, 12])
                .style(theme::obsidian_input)
                .on_input(Message::ModalQueryChanged)
                .on_submit(
                    commands
                        .first()
                        .map(|c| c.message.clone())
                        .unwrap_or(Message::NoOp)
                ),
            button(text("×").font(ui_font).size(15))
                .padding([4, 8])
                .style(theme::icon_btn(false))
                .on_press(Message::CloseModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let items = commands.into_iter().fold(column![].spacing(2), |col, cmd| {
            col.push(
                button(
                    row![
                        text(cmd.label).font(ui_font).size(13).width(Length::Fill),
                        text(cmd.shortcut)
                            .font(ui_font)
                            .size(11)
                            .color(theme::TEXT_FAINT),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([7, 12])
                .style(theme::outline_item)
                .on_press(cmd.message),
            )
        });

        column![
            header,
            h_divider(),
            scrollable(items)
                .height(Length::Fixed(280.0))
                .style(theme::obsidian_scrollable),
        ]
        .spacing(10)
        .width(Length::Fixed(520.0))
        .into()
    }

    fn view_settings_modal(
        &self,
        section: SettingsSection,
        ui_font: Font,
        ui_bold: Font,
    ) -> Element<'_, Message> {
        let nav = column![
            button(text("Editor").font(ui_font).size(13))
                .width(Length::Fill)
                .padding([6, 10])
                .style(theme::nav_item(section == SettingsSection::Editor))
                .on_press(Message::SetSettingsSection(SettingsSection::Editor)),
            button(text("Appearance").font(ui_font).size(13))
                .width(Length::Fill)
                .padding([6, 10])
                .style(theme::nav_item(section == SettingsSection::Appearance))
                .on_press(Message::SetSettingsSection(SettingsSection::Appearance)),
            button(text("About").font(ui_font).size(13))
                .width(Length::Fill)
                .padding([6, 10])
                .style(theme::nav_item(section == SettingsSection::About))
                .on_press(Message::SetSettingsSection(SettingsSection::About)),
        ]
        .spacing(2)
        .width(Length::Fixed(160.0));

        let toggle_chip = |enabled: bool, msg: Message| {
            button(
                text(if enabled { "On" } else { "Off" })
                    .font(ui_font)
                    .size(11),
            )
            .padding([4, 12])
            .style(theme::toggle_btn(enabled))
            .on_press(msg)
        };

        let pane: Element<'_, Message> =
            match section {
                SettingsSection::Editor => column![
                    text("Editor")
                        .font(ui_bold)
                        .size(16)
                        .color(theme::TEXT_NORMAL),
                    h_divider(),
                    setting_row(
                        ui_font,
                        "Readable line length",
                        "Constrain editor column to 700px centered.",
                        toggle_chip(
                            self.settings.readable_line_length,
                            Message::ToggleReadableLineLength
                        )
                        .into(),
                    ),
                    setting_row(
                        ui_font,
                        "Show inline title",
                        "Display the note filename above the body.",
                        toggle_chip(
                            self.settings.show_inline_title,
                            Message::ToggleShowInlineTitle
                        )
                        .into(),
                    ),
                    setting_row(
                        ui_font,
                        "Show properties",
                        "Display the frontmatter/tags panel under the title.",
                        toggle_chip(self.settings.show_properties, Message::ToggleShowProperties)
                            .into(),
                    ),
                ]
                .spacing(14)
                .into(),
                SettingsSection::Appearance => column![
                    text("Appearance")
                        .font(ui_bold)
                        .size(16)
                        .color(theme::TEXT_NORMAL),
                    h_divider(),
                    setting_row(
                        ui_font,
                        "Show ribbon",
                        "Display the far-left vertical action bar.",
                        toggle_chip(self.settings.show_ribbon, Message::ToggleShowRibbon).into(),
                    ),
                    setting_row(
                        ui_font,
                        "Editor font size",
                        "Adjust body text size in pixels.",
                        row![
                            button(text("-").font(ui_font).size(13))
                                .padding([3, 10])
                                .style(theme::quiet_btn)
                                .on_press(Message::DecreaseFontSize),
                            text(format!("{}px", self.settings.editor_font_size))
                                .font(ui_font)
                                .size(13)
                                .color(theme::TEXT_NORMAL),
                            button(text("+").font(ui_font).size(13))
                                .padding([3, 10])
                                .style(theme::quiet_btn)
                                .on_press(Message::IncreaseFontSize),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .into(),
                    ),
                ]
                .spacing(14)
                .into(),
                SettingsSection::About => column![
                text("About").font(ui_bold).size(16).color(theme::TEXT_NORMAL),
                h_divider(),
                text("Zirconium UI — Obsidian-style frontend built with Iced 0.14.")
                    .font(ui_font)
                    .size(13)
                    .color(theme::TEXT_MUTED),
                text("Backend indexing, backlinks, and vault-wide search are ready to be wired up.")
                    .font(ui_font)
                    .size(12)
                    .color(theme::TEXT_FAINT),
            ]
                .spacing(10)
                .into(),
            };

        let header = row![
            text("Settings")
                .font(ui_bold)
                .size(15)
                .color(theme::TEXT_NORMAL)
                .width(Length::Fill),
            button(text("×").font(ui_font).size(15))
                .padding([2, 8])
                .style(theme::icon_btn(false))
                .on_press(Message::CloseModal),
        ]
        .align_y(Alignment::Center);

        column![
            header,
            h_divider(),
            row![
                nav,
                v_divider(),
                container(pane).width(Length::Fill).padding([0, 8])
            ]
            .spacing(12)
            .height(Length::Fixed(300.0)),
        ]
        .spacing(12)
        .width(Length::Fixed(640.0))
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

fn setting_row<'a>(
    ui_font: Font,
    label: &'static str,
    desc: &'static str,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    row![
        column![
            text(label).font(ui_font).size(13).color(theme::TEXT_NORMAL),
            text(desc).font(ui_font).size(11).color(theme::TEXT_FAINT),
        ]
        .spacing(2)
        .width(Length::Fill),
        control,
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .into()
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

fn handle_key(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };

    if matches!(key.as_ref(), Key::Named(Named::Escape)) {
        return Some(Message::CloseModal);
    }

    if !modifiers.command() {
        return None;
    }

    match key.as_ref() {
        Key::Character("s") | Key::Character("S") => Some(Message::Save),
        Key::Character("n") | Key::Character("N") => Some(Message::CreateNote),
        Key::Character("b") | Key::Character("B") => Some(Message::ToggleLeftSidebar),
        Key::Character("e") | Key::Character("E") => Some(Message::ToggleViewMode),
        Key::Character("o") | Key::Character("O") => Some(Message::OpenModal(Modal::QuickSwitcher)),
        Key::Character("p") | Key::Character("P") => {
            Some(Message::OpenModal(Modal::CommandPalette))
        }
        Key::Character(",") => Some(Message::OpenModal(Modal::Settings(SettingsSection::Editor))),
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
