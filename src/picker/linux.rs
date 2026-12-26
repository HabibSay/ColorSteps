//! Portail de bureau XDG, sous Wayland comme sous X11.

use crate::color::Rgb;
use ashpd::{
    Error,
    desktop::{Color, ResponseError},
};

pub async fn pick() -> anyhow::Result<Option<Rgb>> {
    let picked = match Color::pick().send().await {
        Ok(request) => request.response(),
        Err(error) => Err(error),
    };
    match picked {
        Ok(color) => Ok(Some(Rgb::from_unit(
            color.red(),
            color.green(),
            color.blue(),
        ))),
        Err(Error::Response(ResponseError::Cancelled)) => Ok(None),
        Err(error) => Err(error.into()),
    }
}
