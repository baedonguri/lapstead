//! Reading and arranging displays.

use crate::registry;
use lapstead_core::{Display, Rect};
use windows::core::{BOOL, HSTRING};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromRect, DISPLAY_DEVICEW, HDC, HMONITOR,
    MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
};

/// Where a display is, and the part of it that windows may use, without the taskbar.
#[derive(Default)]
pub struct Area {
    pub frame: Rect,
    pub work: Rect,
}

pub fn rect(r: RECT) -> Rect {
    Rect::new(r.left.into(), r.top.into(), (r.right - r.left).into(), (r.bottom - r.top).into())
}

/// The display that shows most of this frame, or the closest one.
pub fn around(frame: &Rect) -> Area {
    let [left, top] = [frame.x, frame.y].map(|v| v.round() as i32);
    let r = RECT { left, top, right: left + frame.w.round() as i32, bottom: top + frame.h.round() as i32 };
    // SAFETY: `r` outlives the call.
    let monitor = unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST) };
    info(monitor).map_or(Area::default(), |i| area(&i))
}

fn area(info: &MONITORINFOEXW) -> Area {
    Area { frame: rect(info.monitorInfo.rcMonitor), work: rect(info.monitorInfo.rcWork) }
}

pub fn read() -> Vec<Display> {
    let screens = Config::read().map_or(vec![], |config| config.screens());
    let displays = monitors().into_iter().filter_map(info).map(|info| {
        // Two displays that show the same are one place for windows, and the first one names it.
        let screen = screens.iter().find(|s| s.source == info.szDevice);
        let mut screen = screen.cloned().unwrap_or_default();
        // The display of a laptop rarely has a name. The interface has a word for it.
        if screen.name.is_empty() && !screen.builtin {
            screen.name = general_name(&info.szDevice);
        }
        let Area { frame, work } = area(&info);
        screen.display(frame, work)
    });
    displays.collect()
}

/// What Windows calls the devices that show the display with this frame. Several can show the same.
pub fn devices_at(frame: &Rect) -> Vec<String> {
    let screens = Config::read().map_or(vec![], |config| config.screens());
    let sources = monitors().into_iter().filter_map(info).filter(|info| area(info).frame == *frame);
    let sources: Vec<_> = sources.map(|info| info.szDevice).collect();
    screens.into_iter().filter(|screen| sources.contains(&screen.source)).map(|screen| screen.device).collect()
}

/// Sets the top left corner of each display, named by its current frame, all in one step. Stays after a restart,
/// like a change in the settings of Windows.
pub fn arrange(moves: &[(Rect, (f64, f64))]) -> windows::core::Result<()> {
    let mut config = Config::read()?;
    for mode in &mut config.modes {
        if mode.infoType != DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE {
            continue;
        }
        // SAFETY: the type checked above says that this part of the union is set.
        let position = unsafe { &mut mode.Anonymous.sourceMode.position };
        let corner = (f64::from(position.x), f64::from(position.y));
        if let Some((_, (x, y))) = moves.iter().find(|(from, _)| (from.x, from.y) == corner) {
            (position.x, position.y) = (x.round() as i32, y.round() as i32);
        }
    }
    let how = SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_SAVE_TO_DATABASE;
    // SAFETY: both lists come from Windows, and only positions in them changed.
    let answer = unsafe { SetDisplayConfig(Some(&config.paths), Some(&config.modes), how) };
    windows::Win32::Foundation::WIN32_ERROR(answer as u32).ok()
}

fn monitors() -> Vec<HMONITOR> {
    unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the pointer given to `EnumDisplayMonitors` below, which calls this only while it runs.
        unsafe { &mut *(list.0 as *mut Vec<HMONITOR>) }.push(monitor);
        true.into()
    }
    let mut list: Vec<HMONITOR> = vec![];
    // SAFETY: `add` gets the pointer to a list of the type it expects, which outlives the call.
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM(&raw mut list as isize)) };
    list
}

/// `None` when it was unplugged a moment ago.
fn info(monitor: HMONITOR) -> Option<MONITORINFOEXW> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: the size says that there is room for the longer of the two types this function can fill.
    let found = unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast::<MONITORINFO>()) };
    found.as_bool().then_some(info)
}

/// What Windows calls a display that has no name of its own, in the language of Windows.
fn general_name(source: &[u16]) -> String {
    let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    // SAFETY: `device` says its size and outlives the call. When it fails, the text stays empty.
    let _ = unsafe { EnumDisplayDevicesW(&HSTRING::from_wide(until_zero(source)), 0, &mut device, 0) };
    text(&device.DeviceString)
}

/// Which displays show what, as Windows keeps it.
struct Config {
    paths: Vec<DISPLAYCONFIG_PATH_INFO>,
    modes: Vec<DISPLAYCONFIG_MODE_INFO>,
}

impl Config {
    fn read() -> windows::core::Result<Self> {
        let (mut paths, mut modes) = (vec![], vec![]);
        let (mut path_count, mut mode_count) = (0, 0);
        // SAFETY: both counts outlive the call.
        unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) }.ok()?;
        paths.resize(path_count as usize, DISPLAYCONFIG_PATH_INFO::default());
        modes.resize(mode_count as usize, DISPLAYCONFIG_MODE_INFO::default());
        // SAFETY: the counts say how much room the lists have, and then how much of it was used. If a display came
        // in between, there is too little, which is an error.
        unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                None,
            )
        }
        .ok()?;
        paths.truncate(path_count as usize);
        modes.truncate(mode_count as usize);
        Ok(Self { paths, modes })
    }

    fn screens(&self) -> Vec<Screen> {
        self.paths.iter().filter_map(Screen::of).collect()
    }
}

/// What Windows and the display itself say about a display.
#[derive(Clone, Default)]
struct Screen {
    /// The name of the picture it shows, which [`info`] has too.
    source: [u16; 32],
    /// The path of the device, such as `\\?\DISPLAY#DEL40F3#5&2c03a83e&0&UID257#{e6f07b5f-…}`.
    device: String,
    vendor: u32,
    model: u32,
    serial: u32,
    builtin: bool,
    name: String,
}

impl Screen {
    fn of(path: &DISPLAYCONFIG_PATH_INFO) -> Option<Self> {
        let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
        source.header = DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            size: size_of_val(&source) as u32,
            adapterId: path.sourceInfo.adapterId,
            id: path.sourceInfo.id,
        };
        let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
        target.header = DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            size: size_of_val(&target) as u32,
            adapterId: path.targetInfo.adapterId,
            id: path.targetInfo.id,
        };
        // SAFETY: each header is the start of a value whose type and size it names.
        let answers =
            unsafe { [DisplayConfigGetDeviceInfo(&mut source.header), DisplayConfigGetDeviceInfo(&mut target.header)] };
        if answers.iter().any(|answer| *answer as u32 != ERROR_SUCCESS.0) {
            return None;
        }
        let device = text(&target.monitorDevicePath);
        Some(Self {
            source: source.viewGdiDeviceName,
            vendor: target.edidManufactureId.into(),
            model: target.edidProductCodeId.into(),
            serial: serial(&device).unwrap_or_default(),
            builtin: is_builtin(target.outputTechnology),
            name: text(&target.monitorFriendlyDeviceName),
            device,
        })
    }

    fn display(self, frame: Rect, visible: Rect) -> Display {
        let Self { vendor, model, serial, builtin, name, .. } = self;
        Display { vendor, model, serial, builtin, name, frame, visible }
    }
}

fn is_builtin(connection: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY) -> bool {
    [
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
    ]
    .contains(&connection)
}

/// The number that tells two displays of one model apart. Windows does not hand it out, but keeps the description
/// the display gave of itself (EDID), which has it. Not every maker sets it.
fn serial(device: &str) -> Option<u32> {
    let key = format!(r"SYSTEM\CurrentControlSet\Enum\{}\Device Parameters", instance(device)?);
    serial_in(&registry::computer_bytes(&key, "EDID")?)
}

/// The place in the registry for a [device](Screen::device).
fn instance(device: &str) -> Option<String> {
    let parts: Vec<&str> = device.strip_prefix(r"\\?\")?.split('#').collect();
    let [kind, model, place, ..] = parts[..] else { return None };
    Some(format!(r"{kind}\{model}\{place}"))
}

fn serial_in(edid: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(edid.get(12..16)?.try_into().ok()?))
}

fn text(letters: &[u16]) -> String {
    String::from_utf16_lossy(until_zero(letters))
}

/// Windows ends a text with a zero. What comes after it means nothing.
fn until_zero(letters: &[u16]) -> &[u16] {
    letters.split(|letter| *letter == 0).next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_has_a_display_under_the_parts_of_its_name() {
        let device = r"\\?\DISPLAY#DEL40F3#5&2c03a83e&0&UID257#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";
        assert_eq!(instance(device).as_deref(), Some(r"DISPLAY\DEL40F3\5&2c03a83e&0&UID257"));
        for other in ["", r"\\?\DISPLAY", "DISPLAY#DEL40F3#5"] {
            assert_eq!(instance(other), None, "{other}");
        }
    }

    #[test]
    fn a_display_describes_its_serial_number() {
        let edid: Vec<u8> = (0..128).collect();
        assert_eq!(serial_in(&edid), Some(0x0f0e_0d0c));
        assert_eq!(serial_in(&edid[..15]), None);
    }
}
