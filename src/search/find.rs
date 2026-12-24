use std::fs;
use std::io;
use std::path::Path;

use globset::{Glob, GlobMatcher};
use ignore::WalkBuilder;

#[derive(Clone, Copy)]
pub enum EntryType {
    Any,
    File,
    Directory,
}

#[derive(Debug)]
pub enum FindError {
    InvalidPattern(globset::Error),
    Io(io::Error),
}

pub fn find(
    path: &str,
    pattern: &str,
    recursive: bool,
    entry_type: EntryType,
) -> Result<Vec<String>, FindError> {
    let root = Path::new(path);

    let metadata = fs::metadata(root).map_err(FindError::Io)?;

    if !metadata.is_dir() {
        return Err(FindError::Io(io::Error::new(
            io::ErrorKind::NotADirectory,
            "Le chemin fourni n'est pas un dossier",
        )));
    }

    // Compilation du pattern une seule fois.
    let matcher: GlobMatcher = Glob::new(pattern)
        .map_err(FindError::InvalidPattern)?
        .compile_matcher();

    // Configuration du parcours.
    let mut builder = WalkBuilder::new(root);
    
    builder
        .hidden(false)
        .ignore(false)
        .git_ignore(false)
        .git_exclude(false)
        .git_global(false)
        .parents(true)
        .follow_links(false)
        .min_depth(Some(1))
        .max_depth(if recursive { None } else { Some(1) });

    let mut results = Vec::new();

    for entry in builder.build() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let file_type = match entry.file_type() {
            Some(file_type) => file_type,
            None => continue,
        };

        let matches_type = match entry_type {
            EntryType::Any => true,
            EntryType::File => file_type.is_file(),
            EntryType::Directory => file_type.is_dir(),
        };

        if !matches_type {
            continue;
        }

        // Le pattern est appliqué au nom, pas au chemin complet.
        if matcher.is_match(Path::new(entry.file_name())) {
            results.push(entry.path().to_string_lossy().into_owned());
        }
    }

    Ok(results)
}
