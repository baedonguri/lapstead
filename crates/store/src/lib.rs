//! Saves layouts as one JSON file, with the settings, the marks of windows and the muted outputs in files of
//! their own next to it. Replace this crate to switch to a database.

#![forbid(unsafe_code)]

use lapstead_core::{Error, Layout, LayoutStore, PinId, Settings, SettingsStore, WindowMark};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Display;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Turns a file of one version into the next. It gets everything in the file except `version`.
type Step = fn(&mut Value) -> Result<(), String>;

/// The way from every older version to this one: `STEPS[0]` reads version 1 and leaves version 2.
/// When the shape of the file changes, add a step and a file like `tests/v1.json` for the version before.
/// A step that was released stays as it is, because files of its version are out there.
const STEPS: &[Step] = &[];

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
    steps: &'static [Step],
}

impl JsonStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path, steps: STEPS }
    }

    /// The version this app writes.
    fn version(&self) -> u32 {
        self.steps.len() as u32 + 1
    }

    /// Brings an older file up to date, one version at a time. Answers whether anything changed.
    fn convert(&self, file: &mut Value, from: u32) -> Result<bool, Error> {
        if from == 0 || from > self.version() {
            return Err(Error::BadVersion(from));
        }
        for step in &self.steps[from as usize - 1..] {
            step(file).map_err(|e| unreadable(&e))?;
        }
        file["version"] = self.version().into();
        Ok(from < self.version())
    }

    /// Where a file of an older version is kept once it was converted, so nothing is lost if a step was wrong.
    fn kept(&self, version: u32) -> PathBuf {
        self.path.with_extension(format!("v{version}.json"))
    }

    fn settings_path(&self) -> PathBuf {
        self.path.with_file_name("settings.json")
    }

    fn muted_path(&self) -> PathBuf {
        self.path.with_file_name("muted.json")
    }

    fn marks_path(&self) -> PathBuf {
        self.path.with_file_name("windows.json")
    }
}

/// Replaces a file in one step, so a crash leaves either the old one or the new one.
fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        private_folder().recursive(true).create(dir)?;
    }
    let temp = path.with_extension("json.tmp");
    let mut f = private_file().write(true).create(true).truncate(true).open(&temp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    fs::rename(&temp, path)?;
    path.parent().map_or(Ok(()), sync_folder)
}

// Window titles hold document and chat names, so only the owner may read them.

#[cfg(unix)]
fn private_folder() -> DirBuilder {
    use std::os::unix::fs::DirBuilderExt;
    let mut folder = DirBuilder::new();
    folder.mode(0o700);
    folder
}

#[cfg(unix)]
fn private_file() -> OpenOptions {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = OpenOptions::new();
    file.mode(0o600);
    file
}

/// Windows already keeps what is in a person's own folder from other people.
#[cfg(not(unix))]
fn private_folder() -> DirBuilder {
    DirBuilder::new()
}

#[cfg(not(unix))]
fn private_file() -> OpenOptions {
    OpenOptions::new()
}

/// Makes a rename last through a power failure. Windows can't open a folder like a file.
fn sync_folder(folder: &Path) -> std::io::Result<()> {
    if cfg!(unix) {
        fs::File::open(folder)?.sync_all()?;
    }
    Ok(())
}

fn unreadable(why: &dyn Display) -> Error {
    Error::Unreadable(why.to_string())
}

fn failed(why: &dyn Display) -> Error {
    Error::SaveFailed(why.to_string())
}

impl LayoutStore for JsonStore {
    fn load(&mut self) -> Result<Vec<Layout>, Error> {
        let text = match fs::read_to_string(&self.path) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(unreadable(&e)),
        };
        let FileVersion { version } = serde_json::from_str(&text).map_err(|e| unreadable(&e))?;
        let mut file: Value = serde_json::from_str(&text).map_err(|e| unreadable(&e))?;
        if self.convert(&mut file, version)? {
            // The next save replaces the file, so the old one is put aside first.
            fs::copy(&self.path, self.kept(version)).map_err(|e| unreadable(&e))?;
        }
        let file: LayoutsFile = serde_json::from_value(file).map_err(|e| unreadable(&e))?;
        Ok(file.layouts)
    }

    fn save(&mut self, layouts: &[Layout]) -> Result<(), Error> {
        let file = LayoutsFile { version: self.version(), layouts: layouts.to_vec() };
        let text = serde_json::to_string_pretty(&file).map_err(|e| failed(&e))?;
        // JSON has no NaN: it would be written as null and lock the person out of every layout.
        serde_json::from_str::<LayoutsFile>(&text).map_err(|e| failed(&e))?;
        write(&self.path, &text).map_err(|e| failed(&e))
    }

    /// Any trouble with this file is an error the caller may ignore: it is written again as windows are seen.
    fn load_marks(&mut self) -> Result<HashMap<PinId, WindowMark>, Error> {
        read_or_default(&self.marks_path())
    }

    fn save_marks(&mut self, marks: &HashMap<PinId, WindowMark>) -> Result<(), Error> {
        let text = serde_json::to_string_pretty(marks).map_err(|e| failed(&e))?;
        write(&self.marks_path(), &text).map_err(|e| failed(&e))
    }

    fn load_muted_outputs(&mut self) -> Result<BTreeSet<String>, Error> {
        read_or_default(&self.muted_path())
    }

    fn save_muted_outputs(&mut self, outputs: &BTreeSet<String>) -> Result<(), Error> {
        let text = serde_json::to_string_pretty(outputs).map_err(|e| failed(&e))?;
        write(&self.muted_path(), &text).map_err(|e| failed(&e))
    }
}

/// For the small files without a version. A missing one is empty.
fn read_or_default<T: DeserializeOwned + Default>(path: &Path) -> Result<T, Error> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(T::default()),
        Err(e) => return Err(unreadable(&e)),
    };
    serde_json::from_str(&text).map_err(|e| unreadable(&e))
}

/// The version of the settings file. A change to its shape needs steps like those for layouts.
const SETTINGS_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct SettingsFile {
    version: u32,
    #[serde(flatten)]
    settings: Settings,
}

impl SettingsStore for JsonStore {
    fn load_settings(&mut self) -> Result<Option<Settings>, Error> {
        let text = match fs::read_to_string(self.settings_path()) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(unreadable(&e)),
        };
        let FileVersion { version } = serde_json::from_str(&text).map_err(|e| unreadable(&e))?;
        if version != SETTINGS_VERSION {
            return Err(Error::BadVersion(version));
        }
        let file: SettingsFile = serde_json::from_str(&text).map_err(|e| unreadable(&e))?;
        Ok(Some(file.settings))
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), Error> {
        let file = SettingsFile { version: SETTINGS_VERSION, settings: settings.clone() };
        let text = serde_json::to_string_pretty(&file).map_err(|e| failed(&e))?;
        write(&self.settings_path(), &text).map_err(|e| failed(&e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapstead_core::{AutoRestore, Pin, Rect, SavedMonitor, SoundOutput};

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
            sound: Some(SoundOutput { id: "BuiltInSpeakerDevice".into(), name: "Speakers".into() }),
            muted: true,
            wallpapers: [("builtin".into(), "/Users/me/Pictures/Sea.heic".into())].into(),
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
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!((mode(path.parent().unwrap()), mode(&path)), (0o700, 0o600));
        }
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
        assert_eq!(JsonStore::new(path).load(), Err(Error::BadVersion(2)));
    }

    /// The file people have on disk. If this fails, the format changed: add a step to `STEPS`.
    #[test]
    fn version_1_files_stay_readable() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layouts.json");
        fs::write(&path, include_str!("../tests/v1.json")).unwrap();
        let mut s = JsonStore::new(path.clone());
        let layouts = s.load().unwrap();
        assert_eq!((layouts[0].name.as_str(), layouts[0].pins[0].app.as_str()), ("Office", "Notes"));
        s.save(&layouts).unwrap();
        let json = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        assert_eq!(json(&fs::read_to_string(&path).unwrap()), json(include_str!("../tests/v1.json")));
    }

    /// What a later version could do: `name` becomes `title`, then every layout gets a color.
    const LATER: &[Step] = &[
        |file| {
            for layout in file["layouts"].as_array_mut().ok_or("no layouts")? {
                layout["title"] = layout["name"].take();
            }
            Ok(())
        },
        |file| {
            for layout in file["layouts"].as_array_mut().ok_or("no layouts")? {
                layout["color"] = "blue".into();
            }
            Ok(())
        },
    ];

    #[test]
    fn an_older_file_is_converted_step_by_step_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layouts.json");
        let later = JsonStore { path: path.clone(), steps: LATER };
        let (v1, v2) =
            (r#"{"version":1,"layouts":[{"name":"Office"}]}"#, r#"{"version":2,"layouts":[{"title":"Home"}]}"#);
        for (text, version, title) in [(v1, 1, "Office"), (v2, 2, "Home")] {
            let mut file: Value = serde_json::from_str(text).unwrap();
            assert_eq!(later.convert(&mut file, version), Ok(true));
            let layout = &file["layouts"][0];
            assert_eq!(
                (file["version"].as_u64(), layout["title"].as_str(), layout["color"].as_str()),
                (Some(3), Some(title), Some("blue"))
            );
        }
        let mut newest = serde_json::json!({ "version": 3, "layouts": [] });
        assert_eq!(later.convert(&mut newest.clone(), 3), Ok(false));
        assert_eq!(later.convert(&mut newest, 4), Err(Error::BadVersion(4)));
        assert_eq!(later.convert(&mut newest, 0), Err(Error::BadVersion(0)));

        // The layouts of version 1 can't be read as what this app saves, but the file was put aside before that.
        fs::write(&path, v1).unwrap();
        let mut later = later;
        assert!(later.load().is_err());
        assert_eq!(fs::read_to_string(dir.path().join("layouts.v1.json")).unwrap(), v1);
        assert_eq!(fs::read_to_string(&path).unwrap(), v1);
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

    /// The file 0.1.0 wrote. Later settings are missing in it.
    #[test]
    fn settings_of_the_first_version_stay_readable() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), r#"{ "version": 1, "auto": "ask", "place": false }"#).unwrap();
        let settings = JsonStore::new(dir.path().join("layouts.json")).load_settings();
        assert_eq!(
            settings,
            Ok(Some(Settings {
                auto: AutoRestore::Ask,
                animate: true,
                place: false,
                magnet: true,
                shortcut: None,
                updates: false
            }))
        );
    }

    #[test]
    fn settings_are_a_file_of_their_own_next_to_the_layouts() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = JsonStore::new(dir.path().join("lapstead/layouts.json"));
        assert_eq!(s.load_settings(), Ok(None), "nothing chosen yet");
        let chosen = Settings {
            auto: AutoRestore::Ask,
            animate: true,
            place: false,
            magnet: true,
            shortcut: None,
            updates: false,
        };
        s.save_settings(&chosen).unwrap();
        assert_eq!(s.load_settings(), Ok(Some(chosen)));
        let text = fs::read_to_string(dir.path().join("lapstead/settings.json")).unwrap();
        let file: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            file,
            serde_json::json!({ "version": 1, "auto": "ask", "animate": true, "place": false, "magnet": true, "shortcut": null, "updates": false })
        );
        assert!(s.load().unwrap().is_empty(), "the layouts are untouched");

        fs::write(dir.path().join("lapstead/settings.json"), r#"{ "version": 2, "auto": "later" }"#).unwrap();
        assert_eq!(s.load_settings(), Err(Error::BadVersion(2)));
    }

    #[test]
    fn muted_outputs_are_kept_apart_from_the_layouts() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = JsonStore::new(dir.path().join("lapstead/layouts.json"));
        assert_eq!(s.load_muted_outputs(), Ok(BTreeSet::new()));
        let outputs = BTreeSet::from(["BuiltInSpeakerDevice".to_string()]);
        s.save_muted_outputs(&outputs).unwrap();
        assert_eq!(s.load_muted_outputs(), Ok(outputs));
    }

    #[test]
    fn marks_are_kept_apart_from_the_layouts() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = JsonStore::new(dir.path().join("lapstead/layouts.json"));
        assert_eq!(s.load_marks(), Ok(HashMap::new()), "no window seen yet");
        let marks = HashMap::from([(PinId::from("w"), WindowMark::from("1-2-3".to_string()))]);
        s.save_marks(&marks).unwrap();
        assert_eq!(s.load_marks(), Ok(marks));
        assert!(s.load().unwrap().is_empty(), "the layouts are untouched");

        fs::write(dir.path().join("lapstead/windows.json"), "{").unwrap();
        assert!(s.load_marks().is_err());
    }
}
