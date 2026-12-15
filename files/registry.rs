//! Windows registry read helpers for Vmix Basic Hd.

pub const APP_KEY: &str = "Software\\Vmix\\Vmix Basic Hd";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmix Basic Hd";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmix Basic Hd") },
        RegValue { name: "Version",     value: String::from("v4.9.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmix Basic Hd") },
        RegValue { name: "Publisher",       value: String::from("Vmix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmix Basic Hd\\uninstall.exe\"") },
    ]
}
