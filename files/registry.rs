//! Windows registry read helpers for Waldorf Largo.

pub const APP_KEY: &str = "Software\\Waldorf\\Waldorf Largo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waldorf Largo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waldorf Largo") },
        RegValue { name: "Version",     value: String::from("v1.3.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waldorf Largo") },
        RegValue { name: "Publisher",       value: String::from("Waldorf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waldorf Largo\\uninstall.exe\"") },
    ]
}
