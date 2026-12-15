//! Windows registry read helpers for Newbluefx Totalfx.

pub const APP_KEY: &str = "Software\\Newbluefx\\Newbluefx Totalfx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Newbluefx Totalfx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Newbluefx Totalfx") },
        RegValue { name: "Version",     value: String::from("v2.3.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Newbluefx Totalfx") },
        RegValue { name: "Publisher",       value: String::from("Newbluefx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Newbluefx Totalfx\\uninstall.exe\"") },
    ]
}
