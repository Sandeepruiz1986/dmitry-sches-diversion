//! Windows registry read helpers for Dmitry Sches Diversion.

pub const APP_KEY: &str = "Software\\Dmitry\\Dmitry Sches Diversion";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dmitry Sches Diversion";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dmitry Sches Diversion") },
        RegValue { name: "Version",     value: String::from("v2.2.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dmitry Sches Diversion") },
        RegValue { name: "Publisher",       value: String::from("Dmitry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dmitry Sches Diversion\\uninstall.exe\"") },
    ]
}
