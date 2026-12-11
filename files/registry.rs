//! Windows registry read helpers for Chaos Cosmos.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos Cosmos";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos Cosmos";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos Cosmos") },
        RegValue { name: "Version",     value: String::from("v4.9.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos Cosmos") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos Cosmos\\uninstall.exe\"") },
    ]
}
