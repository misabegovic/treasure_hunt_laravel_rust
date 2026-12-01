use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::conference::Conference;

/// The web app manifest that makes the hunt installable on players' home screens.
pub async fn show(conference: Section<Conference>) -> impl IntoResponse {
    let manifest: Value = json!({
        "name": conference.short_name,
        "short_name": "Treasure Hunt",
        "description": format!(
            "Explore {} through treasure hunts crafted for {} attendees.",
            conference.city, conference.name
        ),
        "icons": [
            { "src": "/icon.png", "type": "image/png", "sizes": "512x512" },
            { "src": "/icon.png", "type": "image/png", "sizes": "512x512", "purpose": "maskable" },
        ],
        "start_url": "/",
        "display": "standalone",
        "scope": "/",
        "theme_color": conference.theme_color,
        "background_color": "#faf9f7",
        "orientation": "portrait",
    });

    Json(manifest).with_header("content-type", "application/manifest+json")
}
