//! Windows registry read helpers for Elgato Wave Link Studio.

pub const APP_KEY: &str = "Software\\Elgato\\Elgato Wave Link Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Elgato Wave Link Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Elgato Wave Link Studio") },
        RegValue { name: "Version",     value: String::from("v1.7.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Elgato Wave Link Studio") },
        RegValue { name: "Publisher",       value: String::from("Elgato") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Elgato Wave Link Studio\\uninstall.exe\"") },
    ]
}
