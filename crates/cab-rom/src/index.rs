//! **Every ROM a folder holds, by checksum**: the entries of all `.zip` archives a
//! [`crate::RomSource`] can reach, from their central directories alone, so that a set's ROM is
//! found by its CRC-32 and size in whichever archive holds it.
//!
//! A folder on disk is listed once per process and kept; it is listed again when its list of
//! files, or a file's size or modification time, changes, and only changed archives are read
//! again ([`folder_index`]).

use std::collections::HashMap;
use std::sync::Arc;

use forge_zip::Entry;

/// The entries of many archives, found by an entry's CRC-32 and size.
#[derive(Debug, Default)]
pub struct RomIndex {
    archives: Vec<(String, Arc<Vec<Entry>>)>,
    by_rom: HashMap<(u32, u64), Vec<(u32, u32)>>,
}

impl RomIndex {
    /// Indexes `archives`: each archive's file name and its entries.
    #[must_use]
    pub fn new(archives: Vec<(String, Arc<Vec<Entry>>)>) -> Self {
        let mut by_rom: HashMap<(u32, u64), Vec<(u32, u32)>> = HashMap::new();
        for (a, (_, entries)) in archives.iter().enumerate() {
            for (e, entry) in entries.iter().enumerate() {
                if !entry.is_dir() {
                    by_rom
                        .entry((entry.crc32(), entry.size()))
                        .or_default()
                        .push((a as u32, e as u32));
                }
            }
        }
        Self { archives, by_rom }
    }

    /// Indexes archives held in memory, by name; bytes that are not a zip are left out.
    #[must_use]
    pub fn from_memory<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Self {
        Self::new(
            files
                .into_iter()
                .filter(|(name, _)| is_zip_name(name))
                .filter_map(|(name, bytes)| {
                    let archive = forge_zip::Archive::open(bytes).ok()?;
                    Some((name.to_owned(), Arc::new(archive.entries().to_vec())))
                })
                .collect(),
        )
    }

    /// This index and `other` together.
    #[must_use]
    pub fn joined(&self, other: &Self) -> Self {
        Self::new(self.archives.iter().chain(&other.archives).cloned().collect())
    }

    /// The archive and entry that hold a ROM of this CRC-32 and size, other than in the archive
    /// named `except`; the first found.
    #[must_use]
    pub fn find(&self, crc32: u32, size: u64, except: Option<&str>) -> Option<(&str, &Entry)> {
        self.by_rom.get(&(crc32, size))?.iter().find_map(|&(a, e)| {
            let (name, entries) = &self.archives[a as usize];
            if except.is_some_and(|x| x.eq_ignore_ascii_case(name)) {
                return None;
            }
            Some((name.as_str(), &entries[e as usize]))
        })
    }

    /// How many archives it holds.
    #[must_use]
    pub fn archives(&self) -> usize {
        self.archives.len()
    }
}

/// Whether a file name ends in `.zip` in any case.
#[must_use]
pub(crate) fn is_zip_name(name: &str) -> bool {
    name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(".zip")
}

#[cfg(not(target_family = "wasm"))]
mod folder {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, OnceLock, PoisonError};
    use std::time::SystemTime;

    use forge_zip::Entry;

    use super::{RomIndex, is_zip_name};

    /// One file of a folder as it was listed: its size and modification time, and its entries.
    struct Listed {
        len: u64,
        modified: Option<SystemTime>,
        entries: Arc<Vec<Entry>>,
    }

    #[derive(Default)]
    struct Folder {
        files: HashMap<String, Listed>,
        index: Arc<RomIndex>,
    }

    fn folders() -> &'static Mutex<HashMap<PathBuf, Folder>> {
        static FOLDERS: OnceLock<Mutex<HashMap<PathBuf, Folder>>> = OnceLock::new();
        FOLDERS.get_or_init(Mutex::default)
    }

    /// The index of every `.zip` in `dir`, kept for the process and listed again when the
    /// folder's files, their sizes or modification times change. Archives that cannot be read
    /// are left out.
    #[must_use]
    pub fn folder_index(dir: &Path) -> Arc<RomIndex> {
        let Ok(read) = std::fs::read_dir(dir) else { return Arc::default() };
        let mut now: Vec<(String, u64, Option<SystemTime>)> = read
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                if !is_zip_name(&name) {
                    return None;
                }
                let meta = entry.metadata().ok().filter(std::fs::Metadata::is_file)?;
                Some((name, meta.len(), meta.modified().ok()))
            })
            .collect();
        now.sort_by(|a, b| a.0.cmp(&b.0));

        let mut folders = folders().lock().unwrap_or_else(PoisonError::into_inner);
        let folder = folders.entry(dir.to_path_buf()).or_default();
        let same = folder.files.len() == now.len()
            && now.iter().all(|(name, len, modified)| {
                folder.files.get(name).is_some_and(|f| f.len == *len && f.modified == *modified)
            });
        if same && folder.index.archives() == now.len() {
            return Arc::clone(&folder.index);
        }
        let mut files = HashMap::with_capacity(now.len());
        for (name, len, modified) in now {
            let entries = match folder.files.remove(&name) {
                Some(old) if old.len == len && old.modified == modified => old.entries,
                _ => Arc::new(crate::read_zip_directory(&dir.join(&name)).unwrap_or_default()),
            };
            files.insert(name, Listed { len, modified, entries });
        }
        let mut archives: Vec<(String, Arc<Vec<Entry>>)> =
            files.iter().map(|(name, f)| (name.clone(), Arc::clone(&f.entries))).collect();
        archives.sort_by(|a, b| a.0.cmp(&b.0));
        folder.index = Arc::new(RomIndex::new(archives));
        folder.files = files;
        Arc::clone(&folder.index)
    }
}

#[cfg(not(target_family = "wasm"))]
pub use folder::folder_index;

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;
    use crate::build_stored_zip;

    #[test]
    fn a_folder_is_indexed_once_and_again_when_its_files_change() {
        let dir = std::env::temp_dir().join(format!("cab-rom-index-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.zip"), build_stored_zip(&[("one.bin", b"ONE1")])).unwrap();
        std::fs::write(dir.join("notes.txt"), b"not an archive").unwrap();
        let first = folder_index(&dir);
        assert_eq!(first.archives(), 1);
        let one = crate::crc32(b"ONE1");
        assert_eq!(
            first.find(one, 4, None).map(|(a, e)| (a, e.name())),
            Some(("a.zip", "one.bin"))
        );
        assert!(first.find(one, 4, Some("A.ZIP")).is_none(), "the archive itself is left out");
        assert!(Arc::ptr_eq(&first, &folder_index(&dir)), "kept while nothing changes");

        std::fs::write(dir.join("b.zip"), build_stored_zip(&[("two.bin", b"TWO22")])).unwrap();
        let second = folder_index(&dir);
        assert_eq!(second.archives(), 2);
        assert!(second.find(crate::crc32(b"TWO22"), 5, None).is_some());

        std::fs::write(dir.join("a.zip"), build_stored_zip(&[("one.bin", b"ONE1-longer")]))
            .unwrap();
        let third = folder_index(&dir);
        assert!(third.find(one, 4, None).is_none(), "a changed archive is read again");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
