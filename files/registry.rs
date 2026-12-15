//! Windows registry read helpers for Filmlight Baselight Student.

pub const APP_KEY: &str = "Software\\Filmlight\\Filmlight Baselight Student";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Filmlight Baselight Student";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Filmlight Baselight Student") },
        RegValue { name: "Version",     value: String::from("v4.9.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Filmlight Baselight Student") },
        RegValue { name: "Publisher",       value: String::from("Filmlight") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Filmlight Baselight Student\\uninstall.exe\"") },
    ]
}
