use tauri::{command, AppHandle, Runtime, State};

use crate::{models::*, Result, SystemUi};

#[command]
pub async fn set_status_bar_style<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    style: String,
) -> Result<bool> {
    let bar_style = BarStyle::try_from(style.as_str())?;
    system_ui.set_status_bar_style(SetBarStyleRequest { style: bar_style })
}

#[command]
pub async fn set_status_bar_visible<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    visible: bool,
) -> Result<bool> {
    system_ui.set_status_bar_visible(SetVisibleRequest { visible })
}

#[command]
pub async fn set_navigation_bar_style<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    style: String,
) -> Result<bool> {
    let bar_style = BarStyle::try_from(style.as_str())?;
    system_ui.set_navigation_bar_style(SetBarStyleRequest { style: bar_style })
}

#[command]
pub async fn set_home_indicator_auto_hidden<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    hidden: bool,
) -> Result<bool> {
    system_ui.set_home_indicator_auto_hidden(SetHiddenRequest { hidden })
}

#[command]
pub async fn set_edge_to_edge<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    enabled: bool,
) -> Result<bool> {
    system_ui.set_edge_to_edge(SetEnabledRequest { enabled })
}

#[command]
pub async fn set_immersive_mode<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    enabled: bool,
) -> Result<bool> {
    system_ui.set_immersive_mode(SetEnabledRequest { enabled })
}

#[command]
pub async fn set_orientation<R: Runtime>(
    _app: AppHandle<R>,
    system_ui: State<'_, SystemUi<R>>,
    orientation: String,
) -> Result<bool> {
    let orient = Orientation::try_from(orientation.as_str())?;
    system_ui.set_orientation(SetOrientationRequest { orientation: orient })
}
