//! Resolves `!include`d names to files on disk or in the standard library, relative to the including file.

use std::cell::RefCell;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use super::zip;
use crate::file_policy;
use crate::host::Host;
use crate::java::RuntimeException;
use crate::stdlib::Stdlib;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Folder {
    Regular(PathBuf),
    /// PlantUML treats an included library file's own path as its folder, so this is that path.
    Stdlib {
        library: String,
        path: String,
    },
    Zip {
        archive: PathBuf,
        directory: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum InputFile {
    Local(PathBuf),
    Stdlib { library: String, path: String },
    Zip { archive: PathBuf, entry: String },
}

impl InputFile {
    pub(super) fn read(&self, host: &dyn Host) -> Option<Vec<u8>> {
        match self {
            InputFile::Local(path) => host.read_file(path),
            InputFile::Stdlib { library, path } => {
                let file = path.to_lowercase().replace(".puml", "");
                Stdlib::retrieve(library)?.puml_resource(&file)
            }
            InputFile::Zip { archive, entry } => zip::read_entry(&host.read_file(archive)?, entry),
        }
    }

    pub(super) fn parent_folder(&self) -> Folder {
        match self {
            InputFile::Local(path) => {
                Folder::Regular(path.parent().map(Path::to_path_buf).unwrap_or_default())
            }
            InputFile::Stdlib { library, path } => Folder::Stdlib {
                library: library.clone(),
                path: path.clone(),
            },
            InputFile::Zip { archive, entry } => Folder::Zip {
                archive: archive.clone(),
                directory: entry
                    .rsplit_once('/')
                    .map_or_else(String::new, |(parent, _)| parent.to_owned()),
            },
        }
    }

    /// What tells whether a file on disk was included before.
    pub(super) fn identity(&self) -> Option<PathBuf> {
        match self {
            InputFile::Local(path) => Some(normalize(path)),
            InputFile::Stdlib { .. } | InputFile::Zip { .. } => None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct PathSystem {
    current: Folder,
    /// The ZIP archives `!import` named. Clones share them, so that an archive one diagram of a file imports
    /// is there for the next ones too.
    imported: Rc<RefCell<Vec<PathBuf>>>,
}

impl PathSystem {
    pub(crate) fn new(current: Folder) -> Self {
        Self {
            current,
            imported: Rc::default(),
        }
    }

    pub(super) fn current_folder(&self) -> &Folder {
        &self.current
    }

    /// Makes `folder` the base for relative names and returns the previous one, to go back to later.
    pub(super) fn enter(&mut self, folder: Folder) -> Folder {
        std::mem::replace(&mut self.current, folder)
    }

    /// Looks for later files in the archive `name` too; `false` when there is no such file. It is looked for
    /// like an included file, then in the working directory.
    pub(super) fn import(&self, name: &str, host: &dyn Host) -> bool {
        let is_special = name.starts_with('<') || is_url(name);
        let found = if is_special {
            None
        } else {
            self.input_file(name, host).ok().flatten()
        };
        let archive = match found {
            Some(InputFile::Local(path)) => path,
            _ => match existing(host, PathBuf::from(name)) {
                Some(InputFile::Local(path)) => path,
                _ => return false,
            },
        };
        let mut imported = self.imported.borrow_mut();
        if !imported.contains(&archive) {
            imported.push(archive);
        }
        true
    }

    /// Fails for URLs, which rockuml does not fetch.
    /// URLs are not files here: where PlantUML resolves one, it fails right after (it cannot take the
    /// folder of a URL), so they report a runtime failure.
    pub(super) fn input_file(
        &self,
        name: &str,
        host: &dyn Host,
    ) -> Result<Option<InputFile>, RuntimeException> {
        if is_url(name) {
            return Err(RuntimeException);
        }
        if let Some(inner) = name
            .strip_prefix('<')
            .and_then(|rest| rest.strip_suffix('>'))
        {
            let full = inner.to_lowercase();
            let (library, path) = full.split_once('/').ok_or(RuntimeException)?;
            let library = Stdlib::retrieve(library).map(|library| library.name().to_owned());
            return Ok(library.map(|library| InputFile::Stdlib {
                library,
                path: path.to_owned(),
            }));
        }
        if let Some(relative) = name.strip_prefix("::") {
            let relative = relative.strip_prefix('/').unwrap_or(relative);
            return Ok(existing(
                host,
                normalize(&host.current_directory().join(relative)),
            ));
        }
        if let Some(relative) = name.strip_prefix("~/") {
            let Some(home) = host.home_directory() else {
                return Ok(None);
            };
            return Ok(existing(host, normalize(&home.join(relative))));
        }
        let in_current_folder = match &self.current {
            Folder::Regular(directory) => {
                let path = Path::new(name);
                let path = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    directory.join(path)
                };
                existing(host, path)
            }
            Folder::Stdlib { library, path } => Some(InputFile::Stdlib {
                library: library.clone(),
                path: normalize_slashes(&format!("{path}/{name}")),
            }),
            Folder::Zip { archive, directory } => {
                let entry = if name.starts_with('/') {
                    normalize_slashes(name)
                } else {
                    normalize_slashes(&format!("{directory}/{name}"))
                };
                Some(InputFile::Zip {
                    archive: archive.clone(),
                    entry,
                })
            }
        };
        let is_missing = match &in_current_folder {
            Some(file @ InputFile::Zip { .. }) => file.read(host).is_none(),
            Some(_) => false,
            None => true,
        };
        if !is_missing {
            return Ok(in_current_folder);
        }
        let in_archive = self
            .imported
            .borrow()
            .iter()
            .map(|archive| InputFile::Zip {
                archive: archive.clone(),
                entry: normalize_slashes(name),
            })
            .find(|file| file.read(host).is_some());
        Ok(in_archive.or(in_current_folder))
    }
}

fn is_url(name: &str) -> bool {
    name.starts_with("http://") || name.starts_with("https://")
}

/// A file the security profile refuses does not exist for the diagram.
fn existing(host: &dyn Host, path: PathBuf) -> Option<InputFile> {
    (!file_policy::is_forbidden(&path, host) && host.file_exists(&path))
        .then_some(InputFile::Local(path))
}

fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                result.pop();
            }
            Component::CurDir => {}
            other => result.push(other),
        }
    }
    result
}

fn normalize_slashes(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{FakeHost, IsolatedHost};

    #[test]
    #[cfg(feature = "stdlib")]
    fn stdlib_names_resolve_case_insensitively() {
        let paths = PathSystem::new(Folder::Regular(PathBuf::new()));
        let file = paths
            .input_file("<C4/C4_Container>", &IsolatedHost)
            .unwrap();
        assert_eq!(
            file,
            Some(InputFile::Stdlib {
                library: "c4".into(),
                path: "c4_container".into()
            })
        );
        assert!(file.unwrap().read(&IsolatedHost).is_some());
    }

    #[test]
    fn urls_are_not_files() {
        let paths = PathSystem::new(Folder::Regular(PathBuf::new()));
        assert_eq!(
            paths.input_file("https://example.com/x.puml", &IsolatedHost),
            Err(RuntimeException)
        );
    }

    #[test]
    fn files_the_security_profile_refuses_do_not_exist() {
        let mut host = FakeHost::default();
        for path in ["/etc/lib.puml", "/usr/lib.puml"] {
            host.files.insert(PathBuf::from(path), Vec::new());
        }
        let paths = PathSystem::new(Folder::Regular(PathBuf::new()));
        assert_eq!(paths.input_file("/etc/lib.puml", &host), Ok(None));
        assert!(paths.input_file("/usr/lib.puml", &host).unwrap().is_some());
    }

    #[test]
    fn dot_segments_are_collapsed() {
        assert_eq!(normalize_slashes("a/./b/../c"), "a/c");
        assert_eq!(normalize(Path::new("/x/y/../z")), PathBuf::from("/x/z"));
    }
}
