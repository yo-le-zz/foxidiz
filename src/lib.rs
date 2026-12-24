use pyo3::exceptions::{PyOSError, PyValueError};
use pyo3::prelude::*;

mod search;

use search::find::{EntryType, FindError};

fn map_find_error(error: FindError) -> PyErr {
    match error {
        FindError::InvalidPattern(err) => PyValueError::new_err(err.to_string()),
        FindError::Io(err) => PyOSError::new_err(err.to_string()),
    }
}

/// Recherche les fichiers et dossiers.
#[pyfunction]
#[pyo3(signature = (path, pattern, recursive=true))]
fn find(path: &str, pattern: &str, recursive: bool) -> PyResult<Vec<String>> {
    search::find::find(path, pattern, recursive, EntryType::Any)
        .map_err(map_find_error)
}

/// Recherche uniquement les fichiers.
#[pyfunction]
#[pyo3(signature = (path, pattern="*", recursive=true))]
fn find_files(path: &str, pattern: &str, recursive: bool) -> PyResult<Vec<String>> {
    search::find::find(path, pattern, recursive, EntryType::File)
        .map_err(map_find_error)
}

/// Recherche uniquement les dossiers.
#[pyfunction]
#[pyo3(signature = (path, pattern="*", recursive=true))]
fn find_dirs(path: &str, pattern: &str, recursive: bool) -> PyResult<Vec<String>> {
    search::find::find(path, pattern, recursive, EntryType::Directory)
        .map_err(map_find_error)
}

/// Vérifie si un chemin existe.
#[pyfunction]
fn exists(path: &str) -> bool {
    std::path::Path::new(path).exists()
}

/// Compte les fichiers et dossiers correspondant au pattern.
#[pyfunction]
#[pyo3(signature = (path, pattern="*", recursive=true))]
fn count(path: &str, pattern: &str, recursive: bool) -> PyResult<usize> {
    search::find::find(path, pattern, recursive, EntryType::Any)
        .map(|results| results.len())
        .map_err(map_find_error)
}

#[pymodule]
fn foxidiz(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(find, m)?)?;
    m.add_function(wrap_pyfunction!(find_files, m)?)?;
    m.add_function(wrap_pyfunction!(find_dirs, m)?)?;
    m.add_function(wrap_pyfunction!(exists, m)?)?;
    m.add_function(wrap_pyfunction!(count, m)?)?;

    Ok(())
}
