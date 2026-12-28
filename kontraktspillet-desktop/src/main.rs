mod app;
mod logic;
mod view;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Kontraktkontoret".to_string(),
        window_width: 1280,
        window_height: 800,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    app::run().await;
}
