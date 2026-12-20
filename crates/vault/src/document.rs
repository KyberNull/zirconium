use std::io;
use std::path::PathBuf;

pub struct Document {
    pub path: PathBuf,
    pub content: String,
    pub dirty: bool,
}

impl Document {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, io::Error> {
        let path = path.into();
        let content = std::fs::read_to_string(&path)?;
        Ok(Self {
            path,
            content,
            dirty: false,
        })
    }
    pub fn save(&mut self) -> Result<(), io::Error> {
        std::fs::write(&self.path, &self.content)?;
        self.dirty = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io;

    #[test]
    fn open_mutate_save_round_trip() -> io::Result<()> {
        let dir = tempfile::tempdir()?; // `dir` drops here even on panic due to tempfile crate, deleting the temp directory and `note.md`
        let path = dir.path().join("note.md");

        fs::write(&path, "hello")?;

        let mut doc = Document::open(&path)?;
        assert_eq!(doc.content, "hello");

        doc.content = "hello zirconium".to_string();
        doc.dirty = true;
        doc.save()?;
        assert!(!doc.dirty);

        let reloaded = Document::open(&path)?;
        assert_eq!(reloaded.content, "hello zirconium");

        Ok(())
    }
}
