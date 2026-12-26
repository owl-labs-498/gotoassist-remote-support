//! Windows registry read helpers for Gotoassist Remote Support.

pub const APP_KEY: &str = "Software\\Gotoassist\\Gotoassist Remote Support";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gotoassist Remote Support";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gotoassist Remote Support") },
        RegValue { name: "Version",     value: String::from("v4.3.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gotoassist Remote Support") },
        RegValue { name: "Publisher",       value: String::from("Gotoassist") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gotoassist Remote Support\\uninstall.exe\"") },
    ]
}
