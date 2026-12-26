//! Windows registry read helpers for Vmix Hd 27.

pub const APP_KEY: &str = "Software\\Vmix\\Vmix Hd 27";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmix Hd 27";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmix Hd 27") },
        RegValue { name: "Version",     value: String::from("v4.1.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmix Hd 27") },
        RegValue { name: "Publisher",       value: String::from("Vmix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmix Hd 27\\uninstall.exe\"") },
    ]
}
