const COMMANDS: &[&str] = &[
    "set_status_bar_style",
    "set_status_bar_visible",
    "set_navigation_bar_style",
    "set_home_indicator_auto_hidden",
    "set_edge_to_edge",
    "set_immersive_mode",
    "set_orientation",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
