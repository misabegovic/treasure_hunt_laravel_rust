use laravel::head::{Head, Robots};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::admin::{
    attendee_flags, attendee_imports, attendees, clues, dashboard, hunts, locations, teams, treasure_claims,
};

/// Admin pages, mounted under `/admin` for admins only and hidden from search engines.
pub fn routes(route: &mut Router) {
    route
        .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
        .group(|route| {
            route.get("/", dashboard::show);

            resource!(hunts);
            route.post("/hunts/{hunt}/treasure-claim", treasure_claims::store);
            route.delete("/hunts/{hunt}/treasure-claim", treasure_claims::destroy);
            resource!(clues);
            resource!(locations);

            route.get("/attendees/import", attendee_imports::create);
            route.post("/attendees/import", attendee_imports::store);
            resource!(attendees::{index, create, store, destroy});
            route.delete("/attendees/{attendee}/flag", attendee_flags::destroy);

            resource!(teams::{index, show});
        });
}
