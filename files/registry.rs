//! Windows registry read helpers for Semantic Kernel.

pub const APP_KEY: &str = "Software\\Semantic\\Semantic Kernel";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Semantic Kernel";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Semantic Kernel") },
        RegValue { name: "Version",     value: String::from("v2.9.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Semantic Kernel") },
        RegValue { name: "Publisher",       value: String::from("Semantic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Semantic Kernel\\uninstall.exe\"") },
    ]
}
