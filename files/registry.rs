//! Windows registry read helpers for Dmg Audio Track Control.

pub const APP_KEY: &str = "Software\\Dmg\\Dmg Audio Track Control";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dmg Audio Track Control";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dmg Audio Track Control") },
        RegValue { name: "Version",     value: String::from("v1.0.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dmg Audio Track Control") },
        RegValue { name: "Publisher",       value: String::from("Dmg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dmg Audio Track Control\\uninstall.exe\"") },
    ]
}
