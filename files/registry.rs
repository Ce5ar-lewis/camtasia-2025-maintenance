//! Windows registry read helpers for Camtasia 2025 Maintenance.

pub const APP_KEY: &str = "Software\\Camtasia\\Camtasia 2025 Maintenance";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Camtasia 2025 Maintenance";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Camtasia 2025 Maintenance") },
        RegValue { name: "Version",     value: String::from("v3.4.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Camtasia 2025 Maintenance") },
        RegValue { name: "Publisher",       value: String::from("Camtasia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Camtasia 2025 Maintenance\\uninstall.exe\"") },
    ]
}
