//! Windows registry read helpers for Apowersoft Unlimited Premium.

pub const APP_KEY: &str = "Software\\Apowersoft\\Apowersoft Unlimited Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Apowersoft Unlimited Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Apowersoft Unlimited Premium") },
        RegValue { name: "Version",     value: String::from("v3.6.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Apowersoft Unlimited Premium") },
        RegValue { name: "Publisher",       value: String::from("Apowersoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Apowersoft Unlimited Premium\\uninstall.exe\"") },
    ]
}
