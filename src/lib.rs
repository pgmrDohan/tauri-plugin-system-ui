use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

mod commands;
mod error;
mod models;

#[cfg(mobile)]
mod mobile;
#[cfg(not(mobile))]
mod desktop;

pub use error::{Error, Result};

#[cfg(mobile)]
use mobile::SystemUi;
#[cfg(not(mobile))]
use desktop::SystemUi;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("system-ui")
        .invoke_handler(tauri::generate_handler![
            commands::set_status_bar_style,
            commands::set_status_bar_visible,
            commands::set_navigation_bar_style,
            commands::set_home_indicator_auto_hidden,
            commands::set_edge_to_edge,
            commands::set_immersive_mode,
            commands::set_orientation,
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let handle = mobile::init(app, api)?;
            #[cfg(not(mobile))]
            let handle = desktop::init(app, api)?;
            app.manage(handle);
            Ok(())
        })
        .build()
}
