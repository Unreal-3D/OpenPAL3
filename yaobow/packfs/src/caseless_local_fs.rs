use std::{
    fs::{self, File},
    io::{self, ErrorKind},
    path::{Component, Path, PathBuf},
};

use mini_fs::{Entries, LocalFs, Store};

/// Resolves loose game assets with Windows-style ASCII case matching.
pub(crate) struct CaselessLocalFs {
    root: PathBuf,
    local: LocalFs,
}

impl CaselessLocalFs {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            local: LocalFs::new(root),
        }
    }

    fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        let mut resolved = PathBuf::new();
        for component in path.components() {
            let Component::Normal(name) = component else {
                resolved.push(component.as_os_str());
                continue;
            };
            let candidate = resolved.join(name);
            match fs::symlink_metadata(self.root.join(&candidate)) {
                Ok(_) => resolved = candidate,
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    let mut matching = None;
                    for entry in fs::read_dir(self.root.join(&resolved))? {
                        let entry = entry?;
                        if entry.file_name().eq_ignore_ascii_case(name) {
                            matching = Some(entry.file_name());
                            break;
                        }
                    }
                    resolved.push(matching.ok_or_else(|| io::Error::from(ErrorKind::NotFound))?);
                }
                Err(error) => return Err(error),
            }
        }
        Ok(resolved)
    }
}

impl Store for CaselessLocalFs {
    type File = File;

    fn open_path(&self, path: &Path) -> io::Result<File> {
        match self.local.open_path(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                self.local.open_path(&self.resolve(path)?)
            }
            result => result,
        }
    }

    fn entries_path(&self, path: &Path) -> io::Result<Entries<'_>> {
        match self.local.entries_path(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                self.local.entries_path(&self.resolve(path)?)
            }
            result => result,
        }
    }
}
