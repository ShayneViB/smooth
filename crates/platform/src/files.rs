//! Watch for changes to local settings.
use windows::core::HSTRING;
use windows::Win32::Foundation::WAIT_OBJECT_0;
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE};
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};

/// Reports whenever something in a folder is written, renamed or deleted; sleeps in between.
pub fn watch(dir: &std::path::Path, post: crate::Post<()>) {
    let dir = HSTRING::from(dir.as_os_str());
    crate::util::thread("files-watch", move || unsafe {
        let Ok(h) = FindFirstChangeNotificationW(&dir, false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE) else { return };
        while WaitForSingleObject(h, INFINITE) == WAIT_OBJECT_0 {
            // Asked for again first, so that nothing is missed in between.
            let more = FindNextChangeNotification(h).is_ok();
            post(());
            if !more {
                break;
            }
        }
        let _ = FindCloseChangeNotification(h);
    });
}
