//! Windows registry read helpers for Marvelous Designer 14 Enterprise.

pub const APP_KEY: &str = "Software\\Marvelous\\Marvelous Designer 14 Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Marvelous Designer 14 Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Marvelous Designer 14 Enterprise") },
        RegValue { name: "Version",     value: String::from("v2.5.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Marvelous Designer 14 Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Marvelous") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Marvelous Designer 14 Enterprise\\uninstall.exe\"") },
    ]
}
