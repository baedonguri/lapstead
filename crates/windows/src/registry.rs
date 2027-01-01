//! The part of the registry that belongs to the person, where apps may keep things for Windows to read.

use windows::core::{Error, HSTRING};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ,
    RRF_RT_REG_BINARY, RRF_RT_REG_DWORD,
};

/// Writes a text, and creates the key when it is not there yet.
pub fn set_text(key: &str, name: &str, value: &str) -> Result<(), Error> {
    let text: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let bytes = size_of_val(&text[..]) as u32;
    let data = Some(text.as_ptr().cast());
    // SAFETY: `data` points to as many bytes as said, until the call returns.
    let answer =
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, data, bytes) };
    answer.ok()
}

/// Removing what is not there is fine.
pub fn remove(key: &str, name: &str) -> Result<(), Error> {
    // SAFETY: takes no pointers but the two texts, which outlive the call.
    let answer = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) };
    if answer == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        answer.ok()
    }
}

/// Whether there is a value of any type.
pub fn exists(key: &str, name: &str) -> bool {
    // SAFETY: without room for an answer Windows only looks for the value.
    let answer = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            windows::Win32::System::Registry::RRF_RT_ANY,
            None,
            None,
            None,
        )
    };
    answer == ERROR_SUCCESS
}

pub fn number(key: &str, name: &str) -> Option<u32> {
    let mut number = 0_u32;
    let mut length = size_of::<u32>() as u32;
    // SAFETY: `number` has room for the only type asked for, and all outlive the call.
    let answer = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut number).cast()),
            Some(&mut length),
        )
    };
    (answer == ERROR_SUCCESS).then_some(number)
}

pub fn bytes(key: &str, name: &str) -> Option<Vec<u8>> {
    read(HKEY_CURRENT_USER, key, name)
}

/// From the part about the computer, which everyone may read.
pub fn computer_bytes(key: &str, name: &str) -> Option<Vec<u8>> {
    read(HKEY_LOCAL_MACHINE, key, name)
}

fn read(root: HKEY, key: &str, name: &str) -> Option<Vec<u8>> {
    let mut data = vec![0; 1024];
    let mut length = data.len() as u32;
    // SAFETY: `length` says how much room there is behind the pointer, and then how much was written.
    let answer = unsafe {
        RegGetValueW(
            root,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_BINARY,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut length),
        )
    };
    (answer == ERROR_SUCCESS).then(|| {
        data.truncate(length as usize);
        data
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_there_until_it_is_removed() {
        let key = format!(r"Software\Lapstead Test {}", std::process::id());
        assert!(!exists(&key, "name"));
        set_text(&key, "name", "창").unwrap();
        assert!(exists(&key, "name"));
        remove(&key, "name").unwrap();
        assert!(!exists(&key, "name"));
        remove(&key, "name").unwrap();
        // SAFETY: takes no pointers but the text. The key was made above and holds nothing.
        let _ = unsafe { windows::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(&key)) };
    }
}
