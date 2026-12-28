//! Project roots recorded by one MCP client's sessions. Only bounded JSONL headers are read;
//! unchanged files (including ones without a cwd) reuse their cached result across processes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ignore::WalkBuilder;
use serde_json::Value;

type Cache = BTreeMap<PathBuf, (SystemTime, Option<PathBuf>)>;

/// Which session format to read, and where this instance keeps its transcript headers and cache.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectHistory {
    kind: Kind,
    root: PathBuf,
    cache: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Claude,
    Codex,
}

impl ProjectHistory {
    pub fn claude(root: PathBuf, storage: &Path) -> Self {
        Self {
            kind: Kind::Claude,
            root,
            cache: storage.join("claude-project-cwds.json"),
        }
    }

    pub fn codex(root: PathBuf, storage: &Path) -> Self {
        Self {
            kind: Kind::Codex,
            root,
            cache: storage.join("codex-project-cwds.json"),
        }
    }

    fn read_cwd(&self, file: &Path) -> io::Result<Option<PathBuf>> {
        let reader = BufReader::new(File::open(file)?.take(256 * 1024));
        let cwd = |line: &str| {
            let row: Value = serde_json::from_str(line).ok()?;
            let record = match self.kind {
                Kind::Claude => &row,
                Kind::Codex if row.get("type")?.as_str()? == "session_meta" => row.get("payload")?,
                Kind::Codex => return None,
            };
            let cwd = PathBuf::from(record.get("cwd")?.as_str()?);
            cwd.is_absolute().then_some(cwd)
        };
        for line in reader.lines().take(16) {
            if let Some(path) = cwd(&line?) {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    /// Existing project roots, deduplicated. A session in a repository subdirectory belongs to the
    /// nearest checkout (including worktrees); an unversioned workspace remains its own project.
    pub fn projects(&self) -> BTreeSet<PathBuf> {
        let previous: Cache = File::open(&self.cache)
            .ok()
            .and_then(|f| serde_json::from_reader(BufReader::new(f)).ok())
            .unwrap_or_default();
        let mut current = Cache::new();
        let mut walk = WalkBuilder::new(&self.root);
        walk.standard_filters(false);
        if self.kind == Kind::Claude {
            walk.max_depth(Some(2));
        }
        for entry in walk.build().flatten() {
            if !entry.file_type().is_some_and(|kind| kind.is_file())
                || entry.path().extension().is_none_or(|ext| ext != "jsonl")
            {
                continue;
            }
            match self.kind {
                Kind::Claude if entry.depth() != 2 => continue,
                Kind::Codex if !entry.file_name().to_string_lossy().starts_with("rollout-") => continue,
                _ => {}
            }
            let path = entry.path();
            let Some(mtime) = entry.metadata().ok().and_then(|meta| meta.modified().ok()) else {
                continue;
            };
            let cwd = match previous.get(path) {
                Some((stamp, cwd)) if *stamp == mtime => cwd.clone(),
                _ => match self.read_cwd(path) {
                    Ok(cwd) => cwd,
                    Err(_) => continue,
                },
            };
            current.insert(path.to_owned(), (mtime, cwd));
        }
        if current != previous {
            // Concurrent servers may refresh the same disposable cache. Publish only a complete file.
            if let Some(parent) = self.cache.parent()
                && fs::create_dir_all(parent).is_ok()
                && let Ok(mut tmp) = tempfile::NamedTempFile::new_in(parent)
                && serde_json::to_writer(&mut tmp, &current).is_ok()
            {
                let _ = tmp.persist(&self.cache);
            }
        }
        current
            .into_values()
            .filter_map(|(_, cwd)| cwd)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|cwd| cwd.is_dir())
            .filter_map(|cwd| cwd.canonicalize().ok())
            .map(|cwd| {
                cwd.ancestors()
                    .find(|dir| dir.join(".git").exists())
                    .unwrap_or(&cwd)
                    .to_owned()
            })
            .collect()
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn an_unreadable_session_is_retried_without_an_mtime_change() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("sessions");
        let project = dir.path().join("project");
        fs::create_dir_all(root.join("id")).unwrap();
        fs::create_dir(&project).unwrap();
        let session = root.join("id/chat.jsonl");
        fs::write(&session, serde_json::json!({"cwd": project}).to_string()).unwrap();
        let history = ProjectHistory::claude(root, dir.path());
        fs::set_permissions(&session, fs::Permissions::from_mode(0o000)).unwrap();
        let first = history.projects();
        fs::set_permissions(&session, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(first.is_empty());
        assert_eq!(
            history.projects(),
            BTreeSet::from([project.canonicalize().unwrap()])
        );
    }
}
