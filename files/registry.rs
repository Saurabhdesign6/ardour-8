//! Windows registry read helpers for Ardour 8.

pub const APP_KEY: &str = "Software\\Ardour\\Ardour 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ardour 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ardour 8") },
        RegValue { name: "Version",     value: String::from("v2.6.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ardour 8") },
        RegValue { name: "Publisher",       value: String::from("Ardour") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ardour 8\\uninstall.exe\"") },
    ]
}
