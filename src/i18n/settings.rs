//! Chinese translations for the Settings window and its validation errors.

pub(super) fn translate(key: &str) -> Option<&'static str> {
    match key {
        // Language selector on the General page.
        "Language" => Some("语言"),
        "The language Wisp's interface shows." => Some("Wisp 界面使用的语言。"),
        "Follow the system" => Some("跟随系统"),
        // Navigation labels (the PAGES array in native_settings.rs).
        "General" => Some("常规"),
        "Appearance" => Some("外观"),
        "Search" => Some("搜索"),
        "About" => Some("关于"),
        // Window titles.
        "Welcome to {name}" => Some("欢迎使用 {name}"),
        "{name} Settings" => Some("{name} 设置"),
        _ => None,
    }
}