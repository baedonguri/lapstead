//! Picture files: letting the person choose one, showing it in small, and turning one kind into another.

use crate::com::Apartment;
use crate::dialog;
use std::path::Path;
use windows::core::{w, Interface, Result, GUID, HSTRING};
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::{PropVariantToUInt32, PROPVARIANT};
use windows::Win32::System::Com::{
    CoCreateInstance, IStream, CLSCTX_INPROC_SERVER, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET,
};
use windows::Win32::UI::Shell::SHCreateMemStream;

/// The longer side in pixels. Enough for a display that fills the map.
const SIZE: u32 = 1200;

/// Lets the person choose one and waits for them.
pub fn choose() -> Option<String> {
    dialog::open_picture().ok()?.map(one_spelling)
}

/// The same path for the same file. The file dialog and the wallpaper settings can name one in two ways: through a link,
/// in short, or with other capital letters.
pub fn one_spelling(path: String) -> String {
    let real = std::fs::canonicalize(&path).ok().and_then(|real| real.into_os_string().into_string().ok());
    let plain = real.as_deref().map(without_prefix);
    plain.filter(|plain| Path::new(plain).is_file()).unwrap_or(path)
}

/// Rust answers with paths like `\\?\C:\a.png` and `\\?\UNC\server\a.png`, which few other programs understand.
fn without_prefix(path: &str) -> String {
    if let Some(shared) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{shared}");
    }
    path.strip_prefix(r"\\?\").unwrap_or(path).into()
}

/// Whether Windows can read it as a picture.
pub fn is_picture(file: &str) -> bool {
    let _apartment = Apartment::enter();
    factory().and_then(|factory| first_frame(&factory, file)).is_ok()
}

/// A picture file as a small JPEG, turned the way it was taken.
pub fn small(file: &str) -> Option<Vec<u8>> {
    let _apartment = Apartment::enter();
    try_to_shrink(file).ok()
}

fn try_to_shrink(file: &str) -> Result<Vec<u8>> {
    let factory = factory()?;
    let frame = first_frame(&factory, file)?;
    // SAFETY: every object is made here and outlives its use, and `w` and `h` outlive the call.
    unsafe {
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        let (w, h) = fitted(w, h);
        let scaler = factory.CreateBitmapScaler()?;
        scaler.Initialize(&frame, w, h, WICBitmapInterpolationModeFant)?;
        // Turning reads the picture in another order than files have it, so it is kept in memory.
        let small = factory.CreateBitmapFromSource(&scaler, WICBitmapCacheOnLoad)?;
        let turned = factory.CreateBitmapFlipRotator()?;
        turned.Initialize(&small, turn(orientation(&frame).unwrap_or(1)))?;
        let colors = WICConvertBitmapSource(&GUID_WICPixelFormat24bppBGR, &turned)?;
        encoded(&factory, &colors, &GUID_ContainerFormatJpeg)
    }
}

/// A picture file as a BMP, which keeps no transparency. The thread has to be in an [`Apartment`].
pub fn bmp(file: &[u8]) -> Result<Vec<u8>> {
    let factory = factory()?;
    // SAFETY: every object is made here and outlives its use, and the bytes are copied.
    let colors = unsafe {
        let file = SHCreateMemStream(Some(file)).ok_or_else(windows::core::Error::from_thread)?;
        let decoder = factory.CreateDecoderFromStream(&file, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        WICConvertBitmapSource(&GUID_WICPixelFormat24bppBGR, &decoder.GetFrame(0)?)?
    };
    encoded(&factory, &colors, &GUID_ContainerFormatBmp)
}

/// As large as allowed with the same shape, and never larger than it is.
fn fitted(w: u32, h: u32) -> (u32, u32) {
    let share = (f64::from(SIZE) / f64::from(w.max(h).max(1))).min(1.);
    let [w, h] = [w, h].map(|side| (f64::from(side) * share).round().max(1.) as u32);
    (w, h)
}

/// How the camera was held, as a number from 1 to 8. Most pictures don't say.
fn orientation(frame: &IWICBitmapFrameDecode) -> Result<u32> {
    // SAFETY: only reads, and the value outlives the call.
    unsafe {
        let mut value = PROPVARIANT::default();
        frame.GetMetadataQueryReader()?.GetMetadataByName(w!("System.Photo.Orientation"), &mut value)?;
        PropVariantToUInt32(&value)
    }
}

/// What makes a picture upright again. Windows turns first and mirrors then.
fn turn(orientation: u32) -> WICBitmapTransformOptions {
    let mirrored =
        |turn: WICBitmapTransformOptions| WICBitmapTransformOptions(turn.0 | WICBitmapTransformFlipHorizontal.0);
    match orientation {
        2 => WICBitmapTransformFlipHorizontal,
        3 => WICBitmapTransformRotate180,
        4 => WICBitmapTransformFlipVertical,
        5 => mirrored(WICBitmapTransformRotate90),
        6 => WICBitmapTransformRotate90,
        7 => mirrored(WICBitmapTransformRotate270),
        8 => WICBitmapTransformRotate270,
        _ => WICBitmapTransformRotate0,
    }
}

/// The thread has to be in an [`Apartment`] for as long as this is used.
pub fn factory() -> Result<IWICImagingFactory> {
    // SAFETY: asks for the interface that belongs to this class.
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn first_frame(factory: &IWICImagingFactory, file: &str) -> Result<IWICBitmapFrameDecode> {
    // SAFETY: the path outlives the call.
    unsafe {
        let file = HSTRING::from(file);
        factory.CreateDecoderFromFilename(&file, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)
    }
}

/// The bytes of a file with this picture, in one of the formats named `GUID_ContainerFormat…`.
pub fn encoded(factory: &IWICImagingFactory, picture: &impl Interface, format: &GUID) -> Result<Vec<u8>> {
    let picture: IWICBitmapSource = picture.cast()?;
    // SAFETY: every object is made here and outlives its use, and missing arguments are optional.
    unsafe {
        let file = SHCreateMemStream(None).ok_or_else(windows::core::Error::from_thread)?;
        let encoder = factory.CreateEncoder(format, std::ptr::null())?;
        encoder.Initialize(&file, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or_else(windows::core::Error::from_thread)?;
        frame.Initialize(None)?;
        frame.WriteSource(&picture, std::ptr::null())?;
        frame.Commit()?;
        encoder.Commit()?;
        bytes(&file)
    }
}

fn bytes(file: &IStream) -> Result<Vec<u8>> {
    let mut about = STATSTG::default();
    // SAFETY: `about` and `bytes` outlive the calls, and there is as much room as said.
    unsafe {
        file.Stat(&mut about, STATFLAG_NONAME)?;
        file.Seek(0, STREAM_SEEK_SET, None)?;
        let mut bytes = vec![0; about.cbSize as usize];
        file.Read(bytes.as_mut_ptr().cast(), bytes.len() as u32, None).ok()?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICON: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src-tauri/icons/icon.png");
    const TEXT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");

    #[test]
    fn only_a_picture_gets_small() {
        assert!(small(ICON).is_some_and(|jpeg| jpeg.starts_with(&[0xff, 0xd8])));
        assert!(is_picture(ICON));
        for other in [TEXT, r"C:\nowhere.png"] {
            assert_eq!((small(other), is_picture(other)), (None, false), "{other}");
        }
    }

    #[test]
    fn a_picture_keeps_its_shape() {
        assert_eq!(fitted(4000, 3000), (1200, 900));
        assert_eq!(fitted(1000, 4000), (300, 1200));
        assert_eq!(fitted(640, 480), (640, 480));
        assert_eq!(fitted(100_000, 1), (1200, 1));
    }

    #[test]
    fn a_path_is_written_the_usual_way() {
        assert_eq!(without_prefix(r"\\?\C:\Pictures\sea.jpg"), r"C:\Pictures\sea.jpg");
        assert_eq!(without_prefix(r"\\?\UNC\server\sea.jpg"), r"\\server\sea.jpg");
        assert_eq!(without_prefix(r"C:\sea.jpg"), r"C:\sea.jpg");
        assert_eq!(one_spelling(r"C:\nowhere.png".into()), r"C:\nowhere.png");
    }
}
