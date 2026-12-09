//! Windows registry read helpers for Foundry Mari.

pub const APP_KEY: &str = "Software\\Foundry\\Foundry Mari";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foundry Mari";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foundry Mari") },
        RegValue { name: "Version",     value: String::from("v4.7.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foundry Mari") },
        RegValue { name: "Publisher",       value: String::from("Foundry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foundry Mari\\uninstall.exe\"") },
    ]
}
