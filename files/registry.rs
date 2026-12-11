//! Windows registry read helpers for Nugen Audio Monofilter.

pub const APP_KEY: &str = "Software\\Nugen\\Nugen Audio Monofilter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nugen Audio Monofilter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nugen Audio Monofilter") },
        RegValue { name: "Version",     value: String::from("v4.6.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nugen Audio Monofilter") },
        RegValue { name: "Publisher",       value: String::from("Nugen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nugen Audio Monofilter\\uninstall.exe\"") },
    ]
}
