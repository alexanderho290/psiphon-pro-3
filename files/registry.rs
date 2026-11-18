//! Windows registry read helpers for Psiphon Pro 3.

pub const APP_KEY: &str = "Software\\Psiphon\\Psiphon Pro 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Psiphon Pro 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Psiphon Pro 3") },
        RegValue { name: "Version",     value: String::from("v2.6.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Psiphon Pro 3") },
        RegValue { name: "Publisher",       value: String::from("Psiphon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Psiphon Pro 3\\uninstall.exe\"") },
    ]
}
