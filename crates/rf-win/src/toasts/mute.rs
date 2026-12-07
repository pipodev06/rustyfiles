//! Muting the notification banners: Windows' own "Do not disturb" switch.
//!
//! Windows 11 keeps it in one value of the user's registry, `NOC_GLOBAL_SETTING_TOASTS_ENABLED` under
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings`: 0 means banners and sounds are off (the notifications
//! still collect in the list), absent or 1 means they show. The Settings page "Notifications > Do not disturb" reads and writes
//! the same value, so the two always agree. Nothing else is touched.

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const VALUE: &str = "NOC_GLOBAL_SETTING_TOASTS_ENABLED";

/// Whether the banners show (true when Windows has no value for it).
pub fn banners_enabled() -> bool {
    windows_registry::CURRENT_USER.open(KEY).and_then(|k| k.get_u32(VALUE)).map(|v| v != 0).unwrap_or(true)
}

/// Turns the banners on (`true`) or off (`false`). Returns whether the value is as asked afterwards.
pub fn set_banners_enabled(on: bool) -> bool {
    let Ok(key) = windows_registry::CURRENT_USER.create(KEY) else { return false };
    if key.set_u32(VALUE, u32::from(on)).is_err() {
        return false;
    }
    banners_enabled() == on
}

#[cfg(test)]
mod tests {
    /// By hand, on a real desktop (it flips the switch for a moment and puts it back):
    /// `cargo test -p rf-win --lib toasts::mute -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_switch_reads_back_what_was_written_and_the_users_value_is_put_back() {
        let before = super::banners_enabled();
        assert!(super::set_banners_enabled(false));
        assert!(!super::banners_enabled());
        assert!(super::set_banners_enabled(true));
        assert!(super::banners_enabled());
        assert!(super::set_banners_enabled(before));
    }
}
