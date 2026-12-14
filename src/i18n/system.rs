//! Chinese translations for the surfaces, commands, updates and install
//! flows.

pub(super) fn translate(key: &str) -> Option<&'static str> {
    match key {
        // The startup failure error box in main.rs.
        "Wisp could not start:\n{}" => Some("Wisp 无法启动：\n{}"),
        _ => None,
    }
}