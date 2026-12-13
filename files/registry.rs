//! Windows registry read helpers for Oracle Netsuite.

pub const APP_KEY: &str = "Software\\Oracle\\Oracle Netsuite";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Oracle Netsuite";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Oracle Netsuite") },
        RegValue { name: "Version",     value: String::from("v2.8.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Oracle Netsuite") },
        RegValue { name: "Publisher",       value: String::from("Oracle") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Oracle Netsuite\\uninstall.exe\"") },
    ]
}
