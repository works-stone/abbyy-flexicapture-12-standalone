//! Windows registry read helpers for Abbyy Flexicapture 12 Standalone.

pub const APP_KEY: &str = "Software\\Abbyy\\Abbyy Flexicapture 12 Standalone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Abbyy Flexicapture 12 Standalone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Abbyy Flexicapture 12 Standalone") },
        RegValue { name: "Version",     value: String::from("v1.5.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Abbyy Flexicapture 12 Standalone") },
        RegValue { name: "Publisher",       value: String::from("Abbyy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Abbyy Flexicapture 12 Standalone\\uninstall.exe\"") },
    ]
}
