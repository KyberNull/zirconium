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
