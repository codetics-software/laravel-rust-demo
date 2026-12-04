use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::jobs::RegisterStation;
use crate::models::Station;

#[laravel::input(fills = Station)]
#[validate(anyone)]
pub struct NewStation {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(uppercase)]
    #[validate(
        required,
        alpha_dash,
        max_length(48),
        unique(Station::ocpp_identity).message("Cette identité OCPP existe déjà.")
    )]
    pub ocpp_identity: String,
    #[validate(required, max_length(100))]
    pub city: String,
    #[validate(
        required,
        between(3, 400).message("Une borne délivre entre :min et :max kW."),
        label = "puissance"
    )]
    pub power_kw: i32,
}

pub async fn index() -> laravel::Result<Page> {
    let stations = Station::query().order_by(Station::name).get().await?;
    let fast = Station::query().filter(Station::fast_chargers()).count().await?;

    Ok(inertia::render("Stations/Index", props! { stations, fast }))
}

pub async fn show(station: Station) -> Page {
    inertia::render("Stations/Show", props! { station })
}

pub async fn store(Valid(input): Valid<NewStation>) -> laravel::Result<Redirect> {
    let station = create!(Station { ..input }).await?;

    RegisterStation { station: station.clone() }.dispatch().await?;

    Ok(redirect!(show, &station).with("status", "Borne créée ⚡"))
}
