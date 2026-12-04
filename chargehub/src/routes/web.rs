use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{charges, stations, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/stations", stations::index);
    route.post("/stations", stations::store);
    route.get("/stations/{station}", stations::show);
    route.post("/stations/{station}/charges", charges::store);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
