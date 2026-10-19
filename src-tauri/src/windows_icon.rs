use std::io;
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        GWLP_HINSTANCE, GetWindowLongPtrW, ICON_BIG, IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED,
        LoadImageW, SendMessageW, WM_SETICON,
    },
};

/// # Safety
/// The window must be live and owned by the calling thread.
pub unsafe fn set_taskbar_icon(hwnd: HWND) -> io::Result<()> {
    unsafe {
        let module = GetWindowLongPtrW(hwnd, GWLP_HINSTANCE) as _;
        let icon = LoadImageW(
            module,
            tauri::utils::platform::WINDOWS_APP_ICON_RESOURCE_ID as *const u16,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        );
        if icon.is_null() {
            return Err(io::Error::last_os_error());
        }
        // Tauri sets only ICON_SMALL; the taskbar needs the full system-sized icon too.
        SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon as isize);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;
    use windows_sys::Win32::{
        Graphics::Gdi::{BITMAP, DeleteObject, GetObjectW},
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, GetIconInfo, GetSystemMetrics, ICONINFO, SM_CXICON,
            SM_CYICON, WM_GETICON,
        },
    };

    #[test]
    fn taskbar_receives_a_full_system_sized_icon() {
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                windows_sys::w!("STATIC"),
                windows_sys::w!("PyDE icon test"),
                0,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            );
            assert!(!hwnd.is_null());
            assert_eq!(SendMessageW(hwnd, WM_GETICON, ICON_BIG as usize, 0), 0);
            set_taskbar_icon(hwnd).expect("load the native taskbar icon");
            let icon = SendMessageW(hwnd, WM_GETICON, ICON_BIG as usize, 0);
            assert_ne!(icon, 0);
            let mut info = ICONINFO::default();
            assert_ne!(GetIconInfo(icon as _, &mut info), 0);
            let mut bitmap = BITMAP::default();
            assert_ne!(
                GetObjectW(
                    info.hbmColor,
                    size_of::<BITMAP>() as i32,
                    (&mut bitmap as *mut BITMAP).cast(),
                ),
                0,
            );
            DeleteObject(info.hbmColor);
            DeleteObject(info.hbmMask);
            DestroyWindow(hwnd);
            assert_eq!(bitmap.bmWidth, GetSystemMetrics(SM_CXICON));
            assert_eq!(bitmap.bmHeight, GetSystemMetrics(SM_CYICON));
        }
    }
}
