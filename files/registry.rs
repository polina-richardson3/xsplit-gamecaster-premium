//! Windows registry read helpers for Xsplit Gamecaster Premium.

pub const APP_KEY: &str = "Software\\Xsplit\\Xsplit Gamecaster Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xsplit Gamecaster Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xsplit Gamecaster Premium") },
        RegValue { name: "Version",     value: String::from("v4.3.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xsplit Gamecaster Premium") },
        RegValue { name: "Publisher",       value: String::from("Xsplit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xsplit Gamecaster Premium\\uninstall.exe\"") },
    ]
}
