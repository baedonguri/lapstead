//! Saves layouts as one JSON file. Replace this crate to switch to a database.

#![forbid(unsafe_code)]

use lapstead_core::{Layout, LayoutStore};
use serde::{Deserialize, Serialize};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;

/// Raise it when the shape of the file changes, and convert older files in `load`.
const VERSION: u32 = 1;

/// Read first and alone, so a newer file is reported as newer, whatever else it holds.
#[derive(Deserialize)]
struct FileVersion {
    version: u32,
}

#[derive(Serialize, Deserialize)]
struct LayoutsFile {
    version: u32,
    layouts: Vec<Layout>,
}

pub struct JsonStore {
    path: PathBuf,
}

impl JsonStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn write(&self, text: &str) -> std::io::Result<()> {
        // Window titles hold document and chat names, so only the owner may read them.
        if let Some(dir) = self.path.parent() {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
        }
        let temp = self.path.with_extension("json.tmp");
        let mut f = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&temp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        fs::rename(&temp, &self.path)?;
        if let Some(dir) = self.path.parent() {
            File::open(dir)?.sync_all()?;
        }
        Ok(())
    }
}

impl LayoutStore for JsonStore {
    fn load(&mut self) -> Result<Vec<Layout>, String> {
        let text = match fs::read_to_string(&self.path) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(format!("layouts.json could not be read: {e}")),
        };
        let unreadable = |e| format!("layouts.json could not be read: {e}");
        let FileVersion { version } = serde_json::from_str(&text).map_err(unreadable)?;
        if version != VERSION {
            return Err(format!("layouts.json has version {version}, but this app reads version {VERSION}."));
        }
        let file: LayoutsFile = serde_json::from_str(&text).map_err(unreadable)?;
        Ok(file.layouts)
    }

    fn save(&mut self, layouts: &[Layout]) -> Result<(), String> {
        let file = LayoutsFile { version: VERSION, layouts: layouts.to_vec() };
        let text = serde_json::to_string_pretty(&file).map_err(|e| format!("Couldn't save workspaces: {e}"))?;
        // JSON has no NaN: it would be written as null and lock the person out of every layout.
        serde_json::from_str::<LayoutsFile>(&text).map_err(|e| format!("Couldn't save workspaces: {e}"))?;
        self.write(&text).map_err(|e| format!("Couldn't save workspaces: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapstead_core::{Pin, Rect, SavedMonitor};
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn saves_privately_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lapstead/layouts.json");
        let mut s = JsonStore::new(path.clone());
        assert!(s.load().unwrap().is_empty());
        let r = Rect::new(0., 0.1, 0.5, 1. / 3.);
        let layout = Layout {
            id: "p".into(),
            name: "사무실".into(),
            icon: Some("buildings".into()),
            open_apps: true,
            monitors: vec![SavedMonitor { key: "builtin".into(), name: "Built-in".into(), frame: r, visible: r }],
            pins: vec![Pin {
                id: "w".into(),
                bundle_id: "b".into(),
                app: "A".into(),
                title: "T".into(),
                monitor: "builtin".into(),
                rect: r,
            }],
        };
        s.save(std::slice::from_ref(&layout)).unwrap();
        assert_eq!(s.load().unwrap(), [layout]);
        let mode = |p: &std::path::Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(path.parent().unwrap()), mode(&path)), (0o700, 0o600));
    }

    #[test]
    fn broken_or_newer_files_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layouts.json");
        for text in ["{", r#"{"layouts":[]}"#, r#"{"version":2,"layouts":[]}"#] {
            fs::write(&path, text).unwrap();
            assert!(JsonStore::new(path.clone()).load().is_err());
        }
        fs::write(&path, r#"{"version":2,"layouts":[{"another":"shape"}]}"#).unwrap();
        assert!(JsonStore::new(path).load().unwrap_err().contains("has version 2"));
    }

    /// The file people have on disk. If this fails, the format changed: raise `VERSION` and convert.
    #[test]
    fn version_1_files_stay_readable() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layouts.json");
        fs::write(&path, include_str!("../tests/v1.json")).unwrap();
        let mut s = JsonStore::new(path.clone());
        let layouts = s.load().unwrap();
        assert_eq!((layouts[0].name.as_str(), layouts[0].pins[0].app.as_str()), ("Office", "Notes"));
        s.save(&layouts).unwrap();
        let json = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap();
        assert_eq!(json(&fs::read_to_string(&path).unwrap()), json(include_str!("../tests/v1.json")));
    }

    #[test]
    fn a_file_that_could_not_be_read_back_is_not_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layouts.json");
        let mut s = JsonStore::new(path.clone());
        let mut layouts = {
            fs::write(&path, include_str!("../tests/v1.json")).unwrap();
            s.load().unwrap()
        };
        layouts[0].pins[0].rect.w = f64::NAN;
        assert!(s.save(&layouts).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), include_str!("../tests/v1.json"));
    }
}
