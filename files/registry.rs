//! Windows registry read helpers for Impact Soundworks Koto Nation.

pub const APP_KEY: &str = "Software\\Impact\\Impact Soundworks Koto Nation";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Impact Soundworks Koto Nation";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Impact Soundworks Koto Nation") },
        RegValue { name: "Version",     value: String::from("v2.5.0") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Impact Soundworks Koto Nation") },
        RegValue { name: "Publisher",       value: String::from("Impact") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Impact Soundworks Koto Nation\\uninstall.exe\"") },
    ]
}
