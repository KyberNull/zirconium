use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub fn list_markdown_files(dir: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() && path.extension().is_some_and(|ext| ext == "md") {
            files.push(path);
        }
    }

    files.sort();
    Ok(files)
}

fn normalize_note_filename(name: &str) -> io::Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "note name cannot be empty",
        ));
    }

    let filename = if trimmed.ends_with(".md") {
        trimmed.to_string()
    } else {
        format!("{trimmed}.md")
    };

    let mut components = Path::new(&filename).components();
    if !matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "note name must be a plain filename without path separators",
        ));
    }

    Ok(filename)
}

pub fn create_note(dir: impl AsRef<Path>, name: &str) -> io::Result<PathBuf> {
    let filename = normalize_note_filename(name)?;

    let path = dir.as_ref().join(filename);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;

    Ok(path)
}

pub fn rename_note(old_path: impl AsRef<Path>, new_name: &str) -> io::Result<PathBuf> {
    let old_path = old_path.as_ref();
    if old_path.extension().is_none_or(|ext| ext != "md") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "only .md files can be renamed",
        ));
    }

    let filename = normalize_note_filename(new_name)?;
    let parent = old_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let new_path = parent.join(filename);

    if new_path == old_path {
        return Ok(new_path);
    }

    if new_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a note with that name already exists",
        ));
    }

    fs::rename(old_path, &new_path)?;
    Ok(new_path)
}

pub fn delete_note(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    if path.extension().is_none_or(|ext| ext != "md") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "only .md files can be deleted",
        ));
    }

    fs::remove_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io;

    #[test]
    fn list_markdown_files_test() -> io::Result<()> {
        let dir = tempfile::tempdir()?; // `dir` drops here even on panic due to tempfile crate, deleting the temp directory and `note.md`.
        let root = dir.path();

        fs::write(root.join("test3.md"), "# Test 3")?;
        fs::write(root.join("test2.txt"), "Not a markdown file")?;
        fs::write(root.join("test1.md"), "# Test 1")?;
        fs::create_dir(root.join("sub.md"))?;

        let markdown_files = list_markdown_files(root)?;

        assert_eq!(markdown_files.len(), 2);
        assert_eq!(markdown_files[0].file_name().unwrap(), "test1.md");
        assert_eq!(markdown_files[1].file_name().unwrap(), "test3.md");

        Ok(())
    }

    #[test]
    fn create_note_creates_and_refuses_overwrite() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();

        let path = create_note(root, "scratch")?;
        assert_eq!(path, root.join("scratch.md"));
        assert!(path.exists());

        let err = create_note(root, "scratch.md").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

        let empty_err = create_note(root, "   ").unwrap_err();
        assert_eq!(empty_err.kind(), io::ErrorKind::InvalidInput);

        let traversal_err = create_note(root, "../outside").unwrap_err();
        assert_eq!(traversal_err.kind(), io::ErrorKind::InvalidInput);

        let nested_err = create_note(root, "foo/bar").unwrap_err();
        assert_eq!(nested_err.kind(), io::ErrorKind::InvalidInput);

        Ok(())
    }

    #[test]
    fn delete_note_removes_md_and_rejects_other_extensions() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();

        let note = create_note(root, "temp")?;
        assert!(note.exists());

        delete_note(&note)?;
        assert!(!note.exists());

        let txt = root.join("keep.txt");
        fs::write(&txt, "do not delete")?;
        let err = delete_note(&txt).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert!(txt.exists());

        Ok(())
    }

    #[test]
    fn rename_note_renames_and_refuses_overwrite() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();

        let original = create_note(root, "alpha")?;
        fs::write(&original, "hello")?;
        let existing = create_note(root, "beta")?;

        let renamed = rename_note(&original, "gamma")?;
        assert_eq!(renamed, root.join("gamma.md"));
        assert!(!original.exists());
        assert_eq!(fs::read_to_string(&renamed)?, "hello");

        let noop = rename_note(&renamed, "gamma")?;
        assert_eq!(noop, renamed);

        let conflict = rename_note(&renamed, "beta").unwrap_err();
        assert_eq!(conflict.kind(), io::ErrorKind::AlreadyExists);
        assert!(renamed.exists());
        assert!(existing.exists());
        assert_eq!(fs::read_to_string(&existing)?, "");

        let traversal = rename_note(&renamed, "../escape").unwrap_err();
        assert_eq!(traversal.kind(), io::ErrorKind::InvalidInput);

        let nested = rename_note(&renamed, "sub/note").unwrap_err();
        assert_eq!(nested.kind(), io::ErrorKind::InvalidInput);

        Ok(())
    }
}
