use serde::{Deserialize, Serialize};
use crate::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BarStyle {
    Light,
    Dark,
}

impl TryFrom<&str> for BarStyle {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "light" => Ok(BarStyle::Light),
            "dark" => Ok(BarStyle::Dark),
            _ => Err(Error::InvalidArgument(format!(
                "Invalid style: '{}'. Expected 'light' or 'dark'", value
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Orientation {
    Portrait,
    Landscape,
    Auto,
}

impl TryFrom<&str> for Orientation {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "portrait" => Ok(Orientation::Portrait),
            "landscape" => Ok(Orientation::Landscape),
            "auto" => Ok(Orientation::Auto),
            _ => Err(Error::InvalidArgument(format!(
                "Invalid orientation: '{}'. Expected 'portrait', 'landscape', or 'auto'", value
            ))),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetBarStyleRequest {
    pub style: BarStyle,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetVisibleRequest {
    pub visible: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetEnabledRequest {
    pub enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetHiddenRequest {
    pub hidden: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetOrientationRequest {
    pub orientation: Orientation,
}
