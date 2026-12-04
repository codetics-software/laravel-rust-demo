use app::jobs::RegisterStation;
use app::models::Station;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_station_can_be_created(app: Application) {
    let queue = queue::fake();

    app.post("/stations")
        .form([
            ("name", "Nantes Gare"),
            ("ocpp_identity", "ch-nantes-01"),
            ("city", "Nantes"),
            ("power_kw", "150"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("stations", json!({ "ocpp_identity": "CH-NANTES-01" })).await;
    queue.assert_pushed::<RegisterStation>();
}

#[laravel::test]
async fn the_power_must_be_realistic(app: Application) {
    app.post("/stations")
        .form([("name", "Test"), ("ocpp_identity", "T1"), ("city", "Lille"), ("power_kw", "9000")])
        .await
        .assert_invalid(&["power_kw"]);
}

#[laravel::test]
async fn the_api_lists_stations(app: Application) {
    Station::factory().count(3).create().await.unwrap();

    app.get("/api/stations").await.assert_ok().assert_json_count(3);
}
