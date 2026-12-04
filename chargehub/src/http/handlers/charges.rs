use laravel::config::Section;
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::Csms;
use crate::events::ChargeStarted;
use crate::models::{Station, StationStatus};

#[laravel::input]
#[validate(anyone)]
pub struct StartCharge {
    #[validate(required, alpha_num, max_length(20))]
    pub badge: String,
}

/// Démarre une recharge à distance : Laravel -> CSMS Codetics -> borne (OCPP).
pub async fn store(
    mut station: Station,
    csms: Section<Csms>,
    Valid(input): Valid<StartCharge>,
) -> laravel::Result<Redirect> {
    client::post(format!("{}/stations/{}/commands/remote-start", csms.url, station.ocpp_identity))
        .token(&csms.token)
        .json(json!({ "id_token": input.badge, "evse_id": 1 }))
        .ensure_successful()
        .await?;

    update!(station { status: StationStatus::Charging }).await?;

    ChargeStarted { station_id: station.id, badge: input.badge }.dispatch().await?;

    Ok(Redirect::back().with("status", "Recharge démarrée 🔌"))
}
