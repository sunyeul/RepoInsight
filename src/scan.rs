//! Finds the Python files under a path and reads their structure.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;

use crate::structure::{self, FileStructure};

/// A Python file and what was found in it.
#[derive(Debug)]
pub struct SourceFile {
    /// Path relative to the scanned directory.
    pub path: PathBuf,
    /// An error here affects this file only, such as text that is not UTF-8.
    pub structure: Result<FileStructure>,
}

/// Reads every Python file under `root`, sorted by path.
///
/// Skips hidden files, `__pycache__`, anything excluded by `.gitignore`, and
/// anything matching one of the `ignore_globs`, which use `.gitignore` syntax.
pub fn scan(root: &Path, ignore_globs: &[String]) -> Result<Vec<SourceFile>> {
    let mut overrides = OverrideBuilder::new(root);
    for glob in ["__pycache__"]
        .into_iter()
        .chain(ignore_globs.iter().map(String::as_str))
    {
        // In an override, a leading `!` means "ignore".
        overrides
            .add(&format!("!{glob}"))
            .with_context(|| format!("invalid ignore pattern `{glob}`"))?;
    }

    let walk = WalkBuilder::new(root)
        .overrides(overrides.build()?)
        .sort_by_file_name(|a, b| a.cmp(b))
        .build();

    let mut files = Vec::new();
    for entry in walk {
        let entry = entry?;
        let is_file = entry.file_type().is_some_and(|kind| kind.is_file());
        if !is_file || entry.path().extension().is_none_or(|ext| ext != "py") {
            continue;
        }
        files.push(SourceFile {
            path: relative_path(entry.path(), root),
            structure: read_structure(entry.path()),
        });
    }
    Ok(files)
}

fn read_structure(path: &Path) -> Result<FileStructure> {
    let source = fs::read_to_string(path)?;
    structure::parse(&source)
}

/// If `root` is itself a file, stripping it leaves nothing, so use its name.
fn relative_path(path: &Path, root: &Path) -> PathBuf {
    match path.strip_prefix(root) {
        Ok(relative) if !relative.as_os_str().is_empty() => relative.to_owned(),
        _ => path
            .file_name()
            .map_or_else(|| path.to_owned(), PathBuf::from),
    }
}
