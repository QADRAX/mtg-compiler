//! Discover card harness directories under `fixtures/cards/{core,sets}`.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// One harness folder with an `oracle.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureDir {
    pub slug: String,
    pub path: PathBuf,
    /// `Some(set)` when under `sets/<set>/`; `None` for `core/`.
    pub set_code: Option<String>,
}

/// Walks `cards_root/core/*` and `cards_root/sets/<code>/*`.
///
/// Errors if the same slug appears twice.
pub fn discover_fixtures(cards_root: &Path) -> io::Result<Vec<FixtureDir>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let core = cards_root.join("core");
    if core.is_dir() {
        collect_children(&core, None, &mut out, &mut seen)?;
    }

    let sets = cards_root.join("sets");
    if sets.is_dir() {
        for entry in fs::read_dir(&sets)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let code = entry.file_name().to_string_lossy().to_string();
            collect_children(&entry.path(), Some(code), &mut out, &mut seen)?;
        }
    }

    out.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(out)
}

/// Finds a harness by slug under `core/` or `sets/*/`.
pub fn find_fixture(cards_root: &Path, slug: &str) -> io::Result<FixtureDir> {
    discover_fixtures(cards_root)?
        .into_iter()
        .find(|f| f.slug == slug)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("fixture `{slug}` not found under {}", cards_root.display()),
            )
        })
}

fn collect_children(
    parent: &Path,
    set_code: Option<String>,
    out: &mut Vec<FixtureDir>,
    seen: &mut HashSet<String>,
) -> io::Result<()> {
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();
        if !path.join("oracle.json").is_file() {
            continue;
        }
        let slug = entry.file_name().to_string_lossy().to_string();
        if !seen.insert(slug.clone()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("duplicate fixture slug `{slug}`"),
            ));
        }
        out.push(FixtureDir {
            slug,
            path,
            set_code: set_code.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests_unit/fixture_paths.rs"]
mod tests;
