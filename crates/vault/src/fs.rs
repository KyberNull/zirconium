use std::fs;
use std::io;
use std::path::{Path, PathBuf};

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
}
