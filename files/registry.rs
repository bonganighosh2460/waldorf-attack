//! Windows registry read helpers for Waldorf Attack.

pub const APP_KEY: &str = "Software\\Waldorf\\Waldorf Attack";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waldorf Attack";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waldorf Attack") },
        RegValue { name: "Version",     value: String::from("v2.7.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waldorf Attack") },
        RegValue { name: "Publisher",       value: String::from("Waldorf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waldorf Attack\\uninstall.exe\"") },
    ]
}
