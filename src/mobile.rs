use tauri::{plugin::PluginApi, AppHandle, Runtime};
use crate::{models::*, Result};

pub struct SystemUi<R: Runtime>(PluginApi<R, ()>);

pub fn init<R: Runtime>(
    _app: &AppHandle<R>,
    api: PluginApi<R, ()>,
) -> Result<SystemUi<R>> {
    Ok(SystemUi(api))
}

impl<R: Runtime> SystemUi<R> {
    pub fn set_status_bar_style(&self, payload: SetBarStyleRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setStatusBarStyle", payload)
            .map_err(Into::into)
    }

    pub fn set_status_bar_visible(&self, payload: SetVisibleRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setStatusBarVisible", payload)
            .map_err(Into::into)
    }

    pub fn set_navigation_bar_style(&self, payload: SetBarStyleRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setNavigationBarStyle", payload)
            .map_err(Into::into)
    }

    pub fn set_home_indicator_auto_hidden(&self, payload: SetHiddenRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setHomeIndicatorAutoHidden", payload)
            .map_err(Into::into)
    }

    pub fn set_edge_to_edge(&self, payload: SetEnabledRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setEdgeToEdge", payload)
            .map_err(Into::into)
    }

    pub fn set_immersive_mode(&self, payload: SetEnabledRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setImmersiveMode", payload)
            .map_err(Into::into)
    }

    pub fn set_orientation(&self, payload: SetOrientationRequest) -> Result<bool> {
        self.0.run_mobile_plugin("setOrientation", payload)
            .map_err(Into::into)
    }
}
