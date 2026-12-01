use laravel::prelude::*;

use crate::http::handlers::stats;

pub fn routes(route: &mut Router) {
    route.get("/stats", stats::index);

    route.fallback(async || laravel::abort(404));
}
