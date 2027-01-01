//! Saves layouts as one JSON file, with the settings, the marks of windows and the muted outputs in files of
//! their own next to it. Replace this crate to switch to a database.

#![forbid(unsafe_code)]

use lapstead_core::{Action, Error, Layout, LayoutStore, PinId, Settings, SettingsStore, Shortcut, WindowMark};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Map, Value};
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

/// The version of the settings. It stays at 1: every version up to 0.3.0 refuses any other, and someone who goes back to
/// one would lose all their choices. So a new setting only gets a default, and nothing here changes its meaning.
const SETTINGS_VERSION: u32 = 1;

/// The version these steps lead to.
fn newest(steps: &[Step]) -> u32 {
    steps.len() as u32 + 1
}

/// Brings the content of an older file up to date, one version at a time. Answers whether anything changed.
fn convert(steps: &[Step], file: &mut Value, from: u32) -> Result<bool, Error> {
    if from == 0 || from > newest(steps) {
        return Err(Error::BadVersion(from));
    }
    for step in &steps[from as usize - 1..] {
        step(file).map_err(|e| unreadable(&e))?;
    }
    file["version"] = newest(steps).into();
    Ok(from < newest(steps))
}

/// Puts a copy of a file aside that was converted. The next save replaces it, and with the copy nothing is lost if a
/// step was wrong or someone goes back to an older version of the app.
fn keep(path: &Path, version: u32) -> Result<(), Error> {
    fs::copy(path, path.with_extension(format!("v{version}.json"))).map(|_| ()).map_err(|e| unreadable(&e))
}

/// The version of a file and everything in it. The version is read alone, so a newer file is reported as newer, whatever
/// else it holds. Only an object is a file of this app: a list that starts with a number could pass as one, too.
fn versioned(text: &str) -> Result<(u32, Value), Error> {
    let file: Map<String, Value> = serde_json::from_str(text).map_err(|e| unreadable(&e))?;
    let version = file.get("version").and_then(Value::as_u64).and_then(|version| u32::try_from(version).ok());
    Ok((version.ok_or_else(|| unreadable(&"no version"))?, Value::Object(file)))
}

/// What an object in a file has and this version does not know. A later version wrote it, and someone who goes back to
/// this one and forth again should find it still there. It stays out when the object itself is gone by then: what is
/// left of a sound output without its name would be no output, and the file could not be read again.
#[derive(Default)]
struct Unknown {
    /// The object it belongs to, if objects of its kind have names. Another one has nothing to do with it.
    of: Option<Value>,
    fields: Vec<(String, Rest)>,
}

enum Rest {
    /// Nothing of this name is known here.
    Whole(Value),
    /// The name is known, and something in the object is not.
    In(Unknown),
    /// The same for the objects of a list, which are told apart by their names.
    InItems(Vec<Unknown>),
}

/// What tells an object from others of its kind.
fn name_of(object: &Value) -> Option<&Value> {
    object.get("id").or_else(|| object.get("key"))
}

impl Unknown {
    /// Compares what is in a file with what this version would write after reading it.
    fn find(file: &Value, known: &Value) -> Option<Self> {
        let known = known.as_object()?;
        let rest = |(name, value): (&String, &Value)| {
            let rest = match (value, known.get(name)) {
                (_, None) => Rest::Whole(value.clone()),
                (Value::Array(items), Some(Value::Array(known))) => {
                    Rest::InItems(items.iter().zip(known).filter_map(|(item, known)| Self::find(item, known)).collect())
                }
                (_, Some(known)) => Rest::In(Self::find(value, known)?),
            };
            Some((name.clone(), rest))
        };
        let fields: Vec<_> = file.as_object()?.iter().filter_map(rest).collect();
        (!fields.is_empty()).then(|| Self { of: name_of(file).cloned(), fields })
    }

    /// Adds it to what is saved. What is there already stays as it is.
    fn add_to(&self, file: &mut Value) {
        if name_of(file) != self.of.as_ref() {
            return;
        }
        let Some(file) = file.as_object_mut() else { return };
        for (name, rest) in &self.fields {
            match (rest, file.get_mut(name)) {
                (Rest::Whole(value), None) => drop(file.insert(name.clone(), value.clone())),
                (Rest::In(unknown), Some(known)) => unknown.add_to(known),
                (Rest::InItems(unknown), Some(Value::Array(items))) => {
                    for item in items {
                        unknown.iter().for_each(|unknown| unknown.add_to(item));
                    }
                }
                _ => {}
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct LayoutsFile {
    version: u32,
    layouts: Vec<Layout>,
}

pub struct JsonStore {
    path: PathBuf,
    steps: &'static [Step],
    /// As of the last time the files were read.
    unknown_in_layouts: Unknown,
    unknown_in_settings: Unknown,
}

impl JsonStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path, steps: STEPS, unknown_in_layouts: Unknown::default(), unknown_in_settings: Unknown::default() }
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
        keep_out_of_git(dir);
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

/// Many people publish their settings folder, and the titles of windows should not go along unnoticed. Whoever wants
/// that empties this file, and it stays empty. Nothing else depends on it, so a failure is none of saving.
fn keep_out_of_git(folder: &Path) {
    let file = private_file().write(true).create_new(true).open(folder.join(".gitignore"));
    let _ = file
        .and_then(|mut file| file.write_all(b"# Window titles can be private. Empty this file to share them.\n*\n"));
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
        let (version, mut file) = versioned(&text)?;
        if convert(self.steps, &mut file, version)? {
            keep(&self.path, version)?;
        }
        let known: LayoutsFile = serde_json::from_value(file.clone()).map_err(|e| unreadable(&e))?;
        let written = serde_json::to_value(&known).map_err(|e| unreadable(&e))?;
        self.unknown_in_layouts = Unknown::find(&file, &written).unwrap_or_default();
        Ok(known.layouts)
    }

    fn save(&mut self, layouts: &[Layout]) -> Result<(), Error> {
        let file = LayoutsFile { version: newest(self.steps), layouts: layouts.to_vec() };
        let mut file = serde_json::to_value(file).map_err(|e| failed(&e))?;
        self.unknown_in_layouts.add_to(&mut file);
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

#[derive(Serialize, Deserialize)]
struct SettingsFile {
    version: u32,
    #[serde(flatten)]
    settings: Settings,
    /// The one that restores the windows once more, where versions up to 0.3.0 look for it.
    shortcut: Option<Shortcut>,
}

impl SettingsFile {
    fn read(text: &str) -> Result<(Self, Unknown), Error> {
        let (version, mut file) = versioned(text)?;
        if version != SETTINGS_VERSION {
            return Err(Error::BadVersion(version));
        }
        if file.get("shortcuts").is_none() {
            // Up to 0.3.0 there was one shortcut, and it restored the windows.
            let restore = file.get("shortcut").filter(|shortcut| !shortcut.is_null());
            file["shortcuts"] = restore.map_or(json!({}), |shortcut| json!({ "restore": shortcut }));
        }
        let in_file = file.clone();
        if let Some(shortcuts) = file["shortcuts"].as_object_mut() {
            // An action of a later version is no reason to lose all the other settings.
            shortcuts.retain(|name, _| serde_json::from_value::<Action>(json!(name)).is_ok());
        }
        let known: Self = serde_json::from_value(file).map_err(|e| unreadable(&e))?;
        let written = serde_json::to_value(&known).map_err(|e| unreadable(&e))?;
        Ok((known, Unknown::find(&in_file, &written).unwrap_or_default()))
    }
}

impl SettingsStore for JsonStore {
    fn load_settings(&mut self) -> Result<Option<Settings>, Error> {
        let text = match fs::read_to_string(self.settings_path()) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(unreadable(&e)),
        };
        let (file, unknown) = SettingsFile::read(&text)?;
        self.unknown_in_settings = unknown;
        Ok(Some(file.settings))
    }

    fn save_settings(&mut self, settings: &Settings) -> Result<(), Error> {
        let shortcut = settings.shortcuts.get(&Action::Restore).cloned();
        let file = SettingsFile { version: SETTINGS_VERSION, settings: settings.clone(), shortcut };
        let mut file = serde_json::to_value(file).map_err(|e| failed(&e))?;
        self.unknown_in_settings.add_to(&mut file);
        let text = serde_json::to_string_pretty(&file).map_err(|e| failed(&e))?;
        SettingsFile::read(&text).map_err(|e| match e {
            Error::Unreadable(why) => Error::SaveFailed(why),
            other => other,
        })?;
        write(&self.settings_path(), &text).map_err(|e| failed(&e))
    }

    fn keep_unread_settings(&mut self) -> Result<(), Error> {
        let path = self.settings_path();
        fs::copy(&path, path.with_extension("unread.json")).map(drop).map_err(|e| failed(&e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapstead_core::{AutoRestore, Pin, Rect, SavedMonitor, Shortcuts, SoundOutput};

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
            preferred: true,
            monitors: vec![SavedMonitor { key: "builtin".into(), name: "Built-in".into(), frame: r, visible: r }],
            pins: vec![Pin {
                id: "w".into(),
                bundle_id: "b".into(),
                app: "A".into(),
                title: "T".into(),
                monitor: "builtin".into(),
                rect: r,
                full_screen: true,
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
    fn git_leaves_the_files_out_unless_the_person_says_otherwise() {
        let dir = tempfile::tempdir().unwrap();
        let ignored = dir.path().join(".gitignore");
        let mut s = JsonStore::new(dir.path().join("layouts.json"));
        s.save(&[]).unwrap();
        assert!(fs::read_to_string(&ignored).unwrap().ends_with("\n*\n"));
        fs::write(&ignored, "").unwrap();
        s.save(&[]).unwrap();
        assert_eq!(fs::read_to_string(&ignored).unwrap(), "");
    }

    /// Someone may go back to this version from a later one, and forth again.
    #[test]
    fn what_a_later_version_added_is_still_there_after_saving() {
        let dir = tempfile::tempdir().unwrap();
        let (layouts, settings) = (dir.path().join("layouts.json"), dir.path().join("settings.json"));
        let json = |path: &Path| serde_json::from_str::<Value>(&fs::read_to_string(path).unwrap()).unwrap();
        let mut later: Value = serde_json::from_str(include_str!("../tests/v1.json")).unwrap();
        later["layouts"][0]["color"] = json!({ "name": "blue" });
        fs::write(&layouts, later.to_string()).unwrap();
        let keys = json!({ "modifiers": [], "key": "KeyZ" });
        fs::write(
            &settings,
            json!({ "version": 1, "auto": "on", "place": true, "sing": true, "shortcuts": { "dance": keys } })
                .to_string(),
        )
        .unwrap();

        let mut s = JsonStore::new(layouts.clone());
        let mut read = s.load().unwrap();
        read[0].name = "Renamed".into();
        read.insert(0, Layout { id: "new".into(), ..read[0].clone() });
        s.save(&read).unwrap();
        assert_eq!(json(&layouts)["layouts"][1]["color"], later["layouts"][0]["color"]);
        assert_eq!(json(&layouts)["layouts"][1]["name"], "Renamed");
        assert_eq!(json(&layouts)["layouts"][0].get("color"), None, "another workspace has nothing to do with it");

        let mut chosen = s.load_settings().unwrap().unwrap();
        chosen.place = !chosen.place;
        s.save_settings(&chosen).unwrap();
        let saved = json(&settings);
        assert_eq!((&saved["sing"], &saved["place"]), (&json!(true), &json!(chosen.place)));
        assert_eq!(saved["shortcuts"]["dance"], keys);
    }

    /// Each part keeps what belongs to it, and takes it along when it goes.
    #[test]
    fn what_a_later_version_added_to_a_part_goes_with_that_part() {
        let dir = tempfile::tempdir().unwrap();
        let (layouts, settings) = (dir.path().join("layouts.json"), dir.path().join("settings.json"));
        let json = |path: &Path| serde_json::from_str::<Value>(&fs::read_to_string(path).unwrap()).unwrap();
        let mut later: Value = serde_json::from_str(include_str!("../tests/v1.json")).unwrap();
        later["folders"] = json!(["work"]);
        let layout = &mut later["layouts"][0];
        layout["sound"] = json!({ "id": "a", "name": "A", "volume": 30 });
        layout["pins"][0]["desktop"] = json!(2);
        layout["monitors"][0]["rotation"] = json!(90);
        fs::write(&layouts, later.to_string()).unwrap();

        let mut s = JsonStore::new(layouts.clone());
        let mut read = s.load().unwrap();
        s.save(&read).unwrap();
        assert_eq!(json(&layouts), later);

        let another = Pin { id: "new".into(), ..read[0].pins[0].clone() };
        read[0].pins.insert(0, another);
        s.save(&read).unwrap();
        let pins = &json(&layouts)["layouts"][0]["pins"];
        assert_eq!((pins[0].get("desktop"), &pins[1]["desktop"]), (None, &json!(2)));

        for sound in [Some(SoundOutput { id: "b".into(), name: "B".into() }), None] {
            read[0].sound = sound.clone();
            s.save(&read).unwrap();
            let saved = json(&layouts)["layouts"][0].get("sound").cloned();
            assert_eq!(saved, sound.map(|sound| serde_json::to_value(sound).unwrap()));
        }

        let mut held = serde_json::to_value(keys()).unwrap();
        held["hold"] = json!(true);
        let file = json!({ "version": 1, "auto": "on", "place": true, "shortcuts": { "restore": held } });
        fs::write(&settings, file.to_string()).unwrap();
        let mut chosen = s.load_settings().unwrap().unwrap();
        s.save_settings(&chosen).unwrap();
        assert_eq!(json(&settings)["shortcuts"]["restore"]["hold"], true);
        chosen.shortcuts.clear();
        s.save_settings(&chosen).unwrap();
        assert_eq!(s.load_settings(), Ok(Some(chosen)));
    }

    #[test]
    fn broken_or_newer_files_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layouts.json");
        for text in ["{", "[1]", r#"{"layouts":[]}"#, r#"{"version":2,"layouts":[]}"#] {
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
        let (v1, v2) =
            (r#"{"version":1,"layouts":[{"name":"Office"}]}"#, r#"{"version":2,"layouts":[{"title":"Home"}]}"#);
        for (text, version, title) in [(v1, 1, "Office"), (v2, 2, "Home")] {
            let mut file: Value = serde_json::from_str(text).unwrap();
            assert_eq!(convert(LATER, &mut file, version), Ok(true));
            let layout = &file["layouts"][0];
            assert_eq!(
                (file["version"].as_u64(), layout["title"].as_str(), layout["color"].as_str()),
                (Some(3), Some(title), Some("blue"))
            );
        }
        let mut newest = json!({ "version": 3, "layouts": [] });
        assert_eq!(convert(LATER, &mut newest.clone(), 3), Ok(false));
        assert_eq!(convert(LATER, &mut newest, 4), Err(Error::BadVersion(4)));
        assert_eq!(convert(LATER, &mut newest, 0), Err(Error::BadVersion(0)));

        // The layouts of version 1 can't be read as what this app saves, but the file was put aside before that.
        fs::write(&path, v1).unwrap();
        let mut later = JsonStore { steps: LATER, ..JsonStore::new(path.clone()) };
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
                throw: false,
                shake: false,
                hide: true,
                shortcuts: Shortcuts::new(),
                updates: false
            }))
        );
    }

    fn keys() -> Shortcut {
        Shortcut { key: "KeyR".into(), label: "R".into(), ctrl: true, alt: true, ..Shortcut::default() }
    }

    /// The file 0.3.0 wrote, without a shortcut and with one.
    #[test]
    fn the_one_shortcut_of_0_3_restores_the_windows() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = JsonStore::new(dir.path().join("layouts.json"));
        let mut read = |shortcut: Value| {
            let file = json!({ "version": 1, "auto": "on", "animate": true, "place": true, "shortcut": shortcut, "updates": true });
            fs::write(dir.path().join("settings.json"), file.to_string()).unwrap();
            store.load_settings().unwrap().unwrap()
        };
        assert_eq!(read(Value::Null), Settings { updates: true, ..Settings::default() });
        let settings = read(serde_json::to_value(keys()).unwrap());
        assert_eq!(settings.shortcuts, Shortcuts::from([(Action::Restore, keys())]));
    }

    /// Someone may go back to 0.3.0, which reads only version 1 and needs all of these.
    #[test]
    fn version_0_3_0_can_read_the_settings() {
        #[derive(Deserialize)]
        struct Older {
            version: u32,
            auto: AutoRestore,
            animate: bool,
            place: bool,
            shortcut: Option<Shortcut>,
            updates: bool,
        }
        let dir = tempfile::tempdir().unwrap();
        let mut store = JsonStore::new(dir.path().join("layouts.json"));
        let shortcuts = Shortcuts::from([(Action::Restore, keys())]);
        let settings = Settings { auto: AutoRestore::Off, animate: false, shortcuts, ..Settings::default() };
        store.save_settings(&settings).unwrap();
        let file: Older = serde_json::from_str(&fs::read_to_string(dir.path().join("settings.json")).unwrap()).unwrap();
        assert_eq!((file.version, file.auto, file.animate, file.place), (1, AutoRestore::Off, false, true));
        assert_eq!((file.shortcut, file.updates), (Some(keys()), false));
    }

    #[test]
    fn settings_that_cannot_be_read_are_kept_before_others_replace_them() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = JsonStore::new(dir.path().join("layouts.json"));
        for broken in ["[1]", "{ broken"] {
            fs::write(dir.path().join("settings.json"), broken).unwrap();
            assert!(matches!(store.load_settings(), Err(Error::Unreadable(_))));
        }
        store.keep_unread_settings().unwrap();
        store.save_settings(&Settings::default()).unwrap();
        assert_eq!(fs::read_to_string(dir.path().join("settings.unread.json")).unwrap(), "{ broken");
    }

    #[test]
    fn an_action_of_a_later_version_is_left_out() {
        let dir = tempfile::tempdir().unwrap();
        let keys = json!({ "key": "KeyR", "label": "R", "ctrl": true, "alt": true, "shift": false, "meta": false });
        let shortcuts = json!({ "restore": keys, "fly": keys });
        let file = json!({ "version": 1, "auto": "ask", "place": true, "shortcuts": shortcuts });
        fs::write(dir.path().join("settings.json"), file.to_string()).unwrap();
        let settings = JsonStore::new(dir.path().join("layouts.json")).load_settings().unwrap().unwrap();
        assert_eq!(settings.auto, AutoRestore::Ask);
        assert_eq!(settings.shortcuts.into_keys().collect::<Vec<_>>(), [Action::Restore]);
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
            throw: true,
            shake: false,
            hide: true,
            shortcuts: Shortcuts::new(),
            updates: false,
        };
        s.save_settings(&chosen).unwrap();
        assert_eq!(s.load_settings(), Ok(Some(chosen)));
        let text = fs::read_to_string(dir.path().join("lapstead/settings.json")).unwrap();
        let file: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            file,
            json!({ "version": 1, "auto": "ask", "animate": true, "place": false, "magnet": true, "throw": true, "shake": false, "hide": true, "shortcuts": {}, "shortcut": null, "updates": false })
        );
        assert!(s.load().unwrap().is_empty(), "the layouts are untouched");

        fs::write(dir.path().join("lapstead/settings.json"), r#"{ "version": 3, "auto": "later" }"#).unwrap();
        assert_eq!(s.load_settings(), Err(Error::BadVersion(3)));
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
