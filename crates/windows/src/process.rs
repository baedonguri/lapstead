//! A thin, safe wrapper around another process.

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, FILETIME, HANDLE};
use windows::Win32::Storage::Packaging::Appx::{GetApplicationUserModelId, APPLICATION_USER_MODEL_ID_MAX_LENGTH};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// The longest path Windows can hand out.
const LONGEST_PATH: usize = 32_768;

pub struct Process(HANDLE);

impl Process {
    /// Asks only for what Windows also tells about an app that runs as administrator.
    pub fn open(pid: u32) -> Option<Self> {
        // SAFETY: takes no pointers. The handle is ours and closed in `drop`.
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok().map(Self)
    }

    /// The path of its program.
    pub fn path(&self) -> Option<String> {
        let mut text = vec![0; LONGEST_PATH];
        let mut length = text.len() as u32;
        // SAFETY: `length` says how much room there is behind the pointer, and then how much was written.
        unsafe { QueryFullProcessImageNameW(self.0, PROCESS_NAME_WIN32, PWSTR(text.as_mut_ptr()), &mut length) }
            .ok()?;
        Some(String::from_utf16_lossy(&text[..length as usize]))
    }

    /// The name Windows knows an app by that came as a package, for example from the Store.
    pub fn package_app(&self) -> Option<String> {
        let mut text = vec![0; APPLICATION_USER_MODEL_ID_MAX_LENGTH as usize];
        let mut length = text.len() as u32;
        // SAFETY: as in `path`.
        let answer = unsafe { GetApplicationUserModelId(self.0, &mut length, Some(PWSTR(text.as_mut_ptr()))) };
        // The length counts the zero at the end.
        (answer == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..length.saturating_sub(1) as usize]))
    }

    /// When it started, in the finest unit Windows has.
    pub fn started(&self) -> Option<u64> {
        let [mut started, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
        // SAFETY: all four outlive the call.
        unsafe { GetProcessTimes(self.0, &mut started, &mut ended, &mut kernel, &mut user) }.ok()?;
        Some(u64::from(started.dwHighDateTime) << 32 | u64::from(started.dwLowDateTime))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and used by nobody after this.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
