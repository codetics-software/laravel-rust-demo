use laravel::prelude::*;

use crate::models::Station;

pub async fn index() -> laravel::Result<Json<Vec<Station>>> {
    Ok(Json(Station::all().await?))
}

pub async fn show(station: Station) -> Json<Station> {
    Json(station)
}
