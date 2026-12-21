// Windows update check: reports whether a newer GitHub Release exists.
// Nothing is downloaded or installed automatically.

pub use savemyeyes_shared::updater::{display_version, display_version_of, UpdateResult};

/// Check GitHub Releases for a newer version (background thread only).
pub fn check_for_update() -> UpdateResult {
    savemyeyes_shared::updater::check_for_update()
}

/// Open a URL in the default browser (Win32 ShellExecuteW).
pub fn open_url(url: &str) {
    let url_wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    unsafe {
        windows::Win32::UI::Shell::ShellExecuteW(
            None,
            windows::core::PCWSTR(verb.as_ptr()),
            windows::core::PCWSTR(url_wide.as_ptr()),
            None,
            None,
            windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        );
    }
}

/// Ask whether to open the GitHub Releases page for the new version.
pub fn prompt_open_releases_dialog(new_version: &str) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, IDYES, MB_ICONINFORMATION, MB_YESNO,
    };

    let message = format!(
        "A new version (v{}) of SaveMyEyes is available.\n\nOpen the GitHub Releases page in your browser?",
        display_version_of(new_version)
    );
    let msg_wide: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let title_wide: Vec<u16> = "SaveMyEyes Update"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let result = MessageBoxW(
            None,
            PCWSTR(msg_wide.as_ptr()),
            PCWSTR(title_wide.as_ptr()),
            MB_YESNO | MB_ICONINFORMATION,
        );
        result == IDYES
    }
}
