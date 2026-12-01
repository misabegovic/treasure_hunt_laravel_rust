use laravel::prelude::*;
use laravel::view::View;

#[laravel::auth::page(home)]
pub async fn show() -> View {
    view("dashboard.show", ())
}
