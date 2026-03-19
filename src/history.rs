use std::path::{Path, PathBuf};

pub struct PathBufWithHistory {
    paths: Vec<PathBuf>,
    current: usize,
}

impl PathBufWithHistory {
    pub fn new(path: PathBuf) -> Self {
        Self {
            paths: vec![path.into()],
            current: 0,
        }
    }

    pub fn get(&self) -> &Path {
        &self.paths[self.current]
    }

    pub fn set_new(&mut self, new_path: PathBuf) {
        self.current += 1;
        self.paths.truncate(self.current);
        self.paths.push(new_path.into());
    }

    pub fn has_prev(&self) -> bool {
        self.current > 0
    }

    pub fn has_next(&self) -> bool {
        self.current + 1 < self.paths.len()
    }

    pub fn set_prev(&mut self) {
        assert!(self.has_prev());
        self.current -= 1;
    }

    pub fn set_next(&mut self) {
        assert!(self.has_next());
        self.current += 1;
    }
}

impl std::ops::Deref for PathBufWithHistory {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl AsRef<Path> for PathBufWithHistory {
    fn as_ref(&self) -> &Path {
        self
    }
}
