//! Windows registry read helpers for Cerberus Ftp Server Enterprise.

pub const APP_KEY: &str = "Software\\Cerberus\\Cerberus Ftp Server Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cerberus Ftp Server Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cerberus Ftp Server Enterprise") },
        RegValue { name: "Version",     value: String::from("v4.9.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cerberus Ftp Server Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Cerberus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cerberus Ftp Server Enterprise\\uninstall.exe\"") },
    ]
}
