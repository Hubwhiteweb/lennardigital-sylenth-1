//! Windows registry read helpers for Lennardigital Sylenth 1.

pub const APP_KEY: &str = "Software\\Lennardigital\\Lennardigital Sylenth 1";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lennardigital Sylenth 1";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lennardigital Sylenth 1") },
        RegValue { name: "Version",     value: String::from("v2.2.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lennardigital Sylenth 1") },
        RegValue { name: "Publisher",       value: String::from("Lennardigital") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lennardigital Sylenth 1\\uninstall.exe\"") },
    ]
}
