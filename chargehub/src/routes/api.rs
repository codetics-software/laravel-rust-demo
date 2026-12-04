use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api::stations;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/stations", stations::index);
    route.get("/stations/{station}", stations::show);

    route.fallback(async || laravel::abort(404));
}
