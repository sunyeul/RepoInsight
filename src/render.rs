//! Prints scanned files as an indented tree.

use std::fmt::Write;
use std::path::Path;

use crate::scan::SourceFile;
use crate::structure::Definition;

/// Renders `files`, which must be sorted by path.
///
/// Only directories that contain a Python file appear.
pub fn tree(files: &[SourceFile]) -> String {
    let mut out = String::new();
    let mut previous_dir = Path::new("");

    for file in files {
        let dir = file.path.parent().unwrap_or(Path::new(""));
        let shared = previous_dir
            .components()
            .zip(dir.components())
            .take_while(|(a, b)| a == b)
            .count();
        for (depth, part) in dir.components().enumerate().skip(shared) {
            line(&mut out, depth, &format!("{}/", part.as_os_str().display()));
        }
        previous_dir = dir;

        let depth = dir.components().count();
        let name = file.path.file_name().unwrap_or_default().display();
        match &file.structure {
            Ok(structure) => {
                let note = if structure.has_syntax_error {
                    " (syntax error, may be incomplete)"
                } else {
                    ""
                };
                line(&mut out, depth, &format!("{name}{note}"));
                for definition in &structure.definitions {
                    push_definition(&mut out, depth + 1, definition);
                }
            }
            Err(error) => line(&mut out, depth, &format!("{name} (skipped: {error})")),
        }
    }
    out
}

fn push_definition(out: &mut String, depth: usize, definition: &Definition) {
    match definition {
        Definition::Function { name } => line(out, depth, &format!("Function: {name}()")),
        Definition::Class { name, methods } => {
            line(out, depth, &format!("Class: {name}"));
            for method in methods {
                line(out, depth + 1, &format!("Method: {method}()"));
            }
        }
    }
}

fn line(out: &mut String, depth: usize, text: &str) {
    writeln!(out, "{:indent$}{text}", "", indent = depth * 4).expect("writing to a String");
}
