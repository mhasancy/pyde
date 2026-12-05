//! The Windows program file carries the icon GPUI puts on the window, the
//! taskbar and Alt+Tab, and the name and version Explorer and Task Manager
//! show. Without them, PyDE looks like an unknown program.
#![cfg(windows)]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt as _;

use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::System::LibraryLoader::{
    FindResourceW, LOAD_LIBRARY_AS_DATAFILE, LOAD_LIBRARY_AS_IMAGE_RESOURCE, LoadLibraryExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{RT_GROUP_ICON, RT_VERSION};
use windows_sys::core::PCWSTR;

/// Whether the built program holds resource 1 of this kind.
fn has_resource(kind: PCWSTR) -> bool {
    let path: Vec<u16> = OsStr::new(env!("CARGO_BIN_EXE_pyde-app"))
        .encode_wide()
        .chain([0])
        .collect();
    // Loaded as data only: nothing in the program runs.
    let flags = LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE;
    unsafe {
        let module = LoadLibraryExW(path.as_ptr(), std::ptr::null_mut(), flags);
        assert!(!module.is_null(), "the built program could not be opened");
        let found = !FindResourceW(module, 1 as PCWSTR, kind).is_null();
        FreeLibrary(module);
        found
    }
}

#[test]
fn the_program_carries_the_icon_gpui_shows() {
    // GPUI loads icon 1 for every window it opens.
    assert!(has_resource(RT_GROUP_ICON));
}

#[test]
fn the_program_says_its_name_and_version() {
    assert!(has_resource(RT_VERSION));
}
