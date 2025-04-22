use leptos::*;
mod app;
mod models;
mod components;
use log::Level;

fn main() {
    // Initialize console error panic hook
    console_error_panic_hook::set_once();
    
    // Initialize console logging
    console_log::init_with_level(Level::Debug).unwrap();
    
    // Mount the app to the body
    mount_to_body(|| app::App());
}