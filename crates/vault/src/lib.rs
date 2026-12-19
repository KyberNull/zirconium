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
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn open_mutate_save_round_trip() {
        // Build a unique path
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock moved backwards")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "zirconium_test_{}_{}.md",
            std::process::id(),
            nanos
        ));

        // Seed file on disk
        fs::write(&path, "hello").expect("failed to write seed file");

        // Open, mutate, save
        let mut doc = Document::open(&path).expect("failed to open doc");
        assert_eq!(doc.content, "hello");

        doc.content = "hello zirconium".to_string();
        doc.dirty = true;
        doc.save().expect("failed to save doc");
        assert!(!doc.dirty);

        // Re-open from disk and verify
        let reloaded = Document::open(&path).expect("failed to reload doc");
        assert_eq!(reloaded.content, "hello zirconium");

        // Cleanup (note: skipped if an assertion above panics)
        let _ = fs::remove_file(&path);

        // TODO: Because fs::remove_file(&path) sits at the bottom, a panicking assert_eq! leaks the temp file in /tmp.
        // For real test suites, people usually add the tempfile crate as a [dev-dependencies] entry (which auto-deletes on Drop, even on panic)
        // but for Slice 1, keeping Cargo.toml empty and using std::env::temp_dir() is totally fine.
    }
}
