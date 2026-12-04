use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StationStatus {
    Offline,
    Available,
    Charging,
    Faulted,
}

#[model]
pub struct Station {
    pub id: u64,
    pub name: String,
    pub ocpp_identity: String,
    pub city: String,
    pub power_kw: i32,
    #[default]
    pub status: StationStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Station {
    pub fn fast_chargers() -> laravel::db::Condition {
        Station::power_kw.ge(50)
    }
}

#[factory(Station)]
pub struct StationFactory;

impl StationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Station> {
        create!(Station {
            name: fake.company(),
            ocpp_identity: fake.unique().alphanumeric(10),
            city: fake.city(),
            power_kw: fake.pick(&[22, 50, 150, 350]),
        })
    }
}
