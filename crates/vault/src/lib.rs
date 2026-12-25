mod document;
mod fs;

pub use document::Document;
pub use fs::{create_note, delete_note, list_markdown_files, rename_note};
