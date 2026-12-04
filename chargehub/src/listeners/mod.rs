use laravel::event::{Event, listener};

use crate::events::ChargeStarted;

#[listener]
pub async fn log_charge_started(event: Event<ChargeStarted>) {
    tracing::info!(station = event.station_id, badge = %event.badge, "recharge démarrée");
}
