use laravel::config::Section;
use laravel::http::client;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::config::services::Csms;
use crate::models::Station;

/// Déclare la borne auprès du CSMS Codetics, pour qu'elle puisse se connecter en OCPP.
#[derive(Queueable)]
pub struct RegisterStation {
    pub station: Station,
}

#[job]
impl RegisterStation {
    async fn handle(self, csms: Section<Csms>) -> laravel::Result<()> {
        client::post(format!("{}/stations", csms.url))
            .token(&csms.token)
            .json(json!({
                "ocpp_identity": self.station.ocpp_identity,
                "name": self.station.name,
                "city": self.station.city,
                "country_code": "FR",
            }))
            .ensure_successful()
            .await?;

        tracing::info!(identity = %self.station.ocpp_identity, "borne enregistrée dans le CSMS");

        Ok(())
    }
}
