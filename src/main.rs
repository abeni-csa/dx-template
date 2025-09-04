use dioxus::prelude::*;
use dioxus_logger::tracing::{Level, info};

fn main() {
    dioxus_logger::init(Level::INFO).expect("logger failed to init");
    info!("Tailwind App Lunch...");
    dioxus::launch(tailwind_master::app_starter);
}
