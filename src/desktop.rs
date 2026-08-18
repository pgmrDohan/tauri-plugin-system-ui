use tauri::{AppHandle, Runtime};
use crate::{models::*, Error, Result};

pub struct SystemUi<R: Runtime>(AppHandle<R>);

pub fn init<R: Runtime>(
    app: &AppHandle<R>,
    _api: tauri::plugin::PluginApi<R, ()>,
) -> Result<SystemUi<R>> {
    Ok(SystemUi(app.clone()))
}

impl<R: Runtime> SystemUi<R> {
    pub fn set_status_bar_style(&self, _payload: SetBarStyleRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }

    pub fn set_status_bar_visible(&self, _payload: SetVisibleRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }

    pub fn set_navigation_bar_style(&self, _payload: SetBarStyleRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }

    pub fn set_home_indicator_auto_hidden(&self, _payload: SetHiddenRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }

    pub fn set_edge_to_edge(&self, _payload: SetEnabledRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }

    pub fn set_immersive_mode(&self, _payload: SetEnabledRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }

    pub fn set_orientation(&self, _payload: SetOrientationRequest) -> Result<bool> {
        Err(Error::UnsupportedPlatform)
    }
}
