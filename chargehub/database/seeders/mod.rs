use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Station, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    create!([
        Station { name: "Paris Bastille", ocpp_identity: "CH-PARIS-01", city: "Paris", power_kw: 150 },
        Station { name: "Lyon Part-Dieu", ocpp_identity: "CH-LYON-01", city: "Lyon", power_kw: 50 },
        Station { name: "Bordeaux Lac", ocpp_identity: "CH-BDX-01", city: "Bordeaux", power_kw: 22 },
    ])
    .await?;

    Ok(())
}
