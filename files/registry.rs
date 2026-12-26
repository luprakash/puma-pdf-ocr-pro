//! Windows registry read helpers for Puma Pdf Ocr Pro.

pub const APP_KEY: &str = "Software\\Puma\\Puma Pdf Ocr Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Puma Pdf Ocr Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Puma Pdf Ocr Pro") },
        RegValue { name: "Version",     value: String::from("v4.8.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Puma Pdf Ocr Pro") },
        RegValue { name: "Publisher",       value: String::from("Puma") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Puma Pdf Ocr Pro\\uninstall.exe\"") },
    ]
}
