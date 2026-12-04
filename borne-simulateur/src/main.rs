//! Simulateur de borne OCPP 1.6J, pour tester ChargeHub et le CSMS Codetics.
//!
//! cargo run -- CH-PARIS-01 [ws://127.0.0.1:9000/ocpp]

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let identity = args.next().unwrap_or_else(|| "CH-PARIS-01".into());
    let base = args.next().unwrap_or_else(|| "ws://127.0.0.1:9000/ocpp".into());

    let mut request = format!("{base}/{identity}").into_client_request()?;
    request.headers_mut().insert("Sec-WebSocket-Protocol", "ocpp1.6".parse()?);

    let (ws, _) = connect_async(request).await?;
    let (mut tx, mut rx) = ws.split();
    println!("🔌 {identity} connectée au CSMS");

    let mut next_id = 0u32;
    let mut call = |action: &str, payload: Value| {
        next_id += 1;
        println!("→ {action} {payload}");
        Message::text(json!([2, next_id.to_string(), action, payload]).to_string())
    };

    tx.send(call(
        "BootNotification",
        json!({ "chargePointVendor": "Codetics", "chargePointModel": "Simulateur" }),
    ))
    .await?;
    tx.send(call(
        "StatusNotification",
        json!({ "connectorId": 1, "errorCode": "NoError", "status": "Available" }),
    ))
    .await?;

    while let Some(message) = rx.next().await {
        let Message::Text(text) = message? else { continue };
        let frame: Value = serde_json::from_str(&text)?;

        match frame[0].as_i64() {
            Some(3) => println!("← réponse {}", frame[2]),
            Some(2) => {
                let (id, action, payload) = (&frame[1], frame[2].as_str().unwrap_or(""), &frame[3]);
                println!("← {action} {payload}");

                tx.send(Message::text(json!([3, id, { "status": "Accepted" }]).to_string()))
                    .await?;

                if action == "RemoteStartTransaction" {
                    let tag = payload["idTag"].clone();
                    tx.send(call(
                        "StartTransaction",
                        json!({ "connectorId": 1, "idTag": tag, "meterStart": 0, "timestamp": now() }),
                    ))
                    .await?;
                    tx.send(call(
                        "StatusNotification",
                        json!({ "connectorId": 1, "errorCode": "NoError", "status": "Charging" }),
                    ))
                    .await?;
                    println!("⚡ Recharge en cours pour le badge {tag}");
                }
            }
            _ => println!("← {text}"),
        }
    }

    Ok(())
}
