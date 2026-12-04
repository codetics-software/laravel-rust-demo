use laravel::event::Event;

#[derive(Event)]
pub struct ChargeStarted {
    pub station_id: u64,
    pub badge: String,
}
