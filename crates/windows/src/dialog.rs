//! The file dialogs of Windows. They wait for the person.

use crate::com::{self, Apartment};
use crate::window::Handle;
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, FileSaveDialog, IFileDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

/// The path of a picture file. `None` when the person chose nothing.
pub fn open_picture() -> Result<Option<String>> {
    on_own_thread(|| {
        // SAFETY: asks for the interface that belongs to this class, and takes no pointers.
        let dialog: IFileDialog = unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }?;
        // SAFETY: takes no pointers.
        unsafe { dialog.SetOptions(dialog.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST) }?;
        ask(&dialog, w!("*.jpg;*.jpeg;*.jfif;*.png;*.bmp;*.gif;*.tif;*.tiff;*.heic"))
    })
}

/// Where to save a PNG. `None` when the person chose nothing.
pub fn save_png() -> Result<Option<String>> {
    on_own_thread(|| {
        // SAFETY: asks for the interface that belongs to this class.
        let dialog: IFileDialog = unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER) }?;
        // SAFETY: the texts are constants.
        unsafe {
            dialog.SetOptions(dialog.GetOptions()? | FOS_FORCEFILESYSTEM)?;
            dialog.SetFileName(w!("Lapstead.png"))?;
            dialog.SetDefaultExtension(w!("png"))?;
        }
        ask(&dialog, w!("*.png"))
    })
}

/// The dialogs want a thread that is signed in for windows, which the one of the caller may not be.
fn on_own_thread(ask: fn() -> Result<Option<String>>) -> Result<Option<String>> {
    let work = move || {
        let _apartment = Apartment::enter_for_windows();
        ask()
    };
    let thread = std::thread::Builder::new().name("dialog".into()).spawn(work)?;
    thread.join().expect("the dialog does not panic")
}

/// `kinds` stands in the dialog as it is, so it needs no words.
fn ask(dialog: &IFileDialog, kinds: PCWSTR) -> Result<Option<String>> {
    // SAFETY: the texts are constants, and the path is ours.
    unsafe {
        dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: kinds, pszSpec: kinds }])?;
        // In front of the window of this app, which waits for the answer.
        let window = GetForegroundWindow();
        let shown = dialog.Show(Some(window).filter(|window| Handle::new(*window).pid() == std::process::id()));
        if shown.as_ref().is_err_and(|e| e.code() == ERROR_CANCELLED.to_hresult()) {
            return Ok(None);
        }
        shown?;
        com::text(dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?).map(Some)
    }
}
