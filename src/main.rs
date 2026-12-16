mod app;
mod components;
mod i18n;

use app::App;
use leptos::*;

fn main() {
    mount_to_body(|| view! { <App /> });
}
