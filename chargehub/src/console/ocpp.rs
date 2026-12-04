use std::sync::Arc;

use laravel::console::{Console, command};
use ocpp_service::store::MemoryStore;
use ocpp_service::{Listeners, build_state, config::Config, serve};
use tokio::net::TcpListener;
use tokio::sync::watch;

/// Démarre le CSMS OCPP de Codetics (crate codetics-ocpp-service).
#[command("ocpp:serve")]
async fn ocpp_serve(console: &mut Console) -> laravel::Result<()> {
    let cfg = Config::from_env().map_err(laravel::Error::msg)?;

    let ocpp = TcpListener::bind(cfg.ocpp_listen.expect("OCPP_LISTEN")).await?;
    let api = TcpListener::bind(cfg.api_listen).await?;

    console.success(format!(
        "CSMS Codetics : OCPP sur ws://{} — API sur http://{}",
        cfg.ocpp_listen.unwrap(),
        cfg.api_listen
    ));

    let (_stop, shutdown) = watch::channel(false);
    let app = build_state(cfg, Arc::new(MemoryStore::new()), shutdown, None);

    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    serve(app, Listeners { ocpp: Some(ocpp), ocpp_tls: None, api }, ctrl_c).await?;

    Ok(())
}
