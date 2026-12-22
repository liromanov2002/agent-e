//! Windows registry read helpers for Agent E.

pub const APP_KEY: &str = "Software\\Agent\\Agent E";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Agent E";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Agent E") },
        RegValue { name: "Version",     value: String::from("v3.0.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Agent E") },
        RegValue { name: "Publisher",       value: String::from("Agent") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Agent E\\uninstall.exe\"") },
    ]
}
