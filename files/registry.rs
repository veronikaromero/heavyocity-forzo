//! Windows registry read helpers for Heavyocity Forzo.

pub const APP_KEY: &str = "Software\\Heavyocity\\Heavyocity Forzo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Heavyocity Forzo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Heavyocity Forzo") },
        RegValue { name: "Version",     value: String::from("v1.7.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Heavyocity Forzo") },
        RegValue { name: "Publisher",       value: String::from("Heavyocity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Heavyocity Forzo\\uninstall.exe\"") },
    ]
}
