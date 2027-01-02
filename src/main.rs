#![allow(
    non_snake_case,
    non_camel_case_types,
    dead_code,
    unused_variables,
    unused_mut,
    unused_imports,
    unused_parens,
    unused_assignments,
    unreachable_patterns,
    clippy::all
)]

mod app;
mod body_wave;
mod builtins;
mod cat_view;
mod catalog;
mod checks;
mod cursor_image_probe;
mod effects;
mod follower;
mod kernel;
mod math;
mod model;
mod overlay;
mod palette;
mod pose;
mod powers;
mod renderer;
mod rig;
mod rig_profile;
mod safety;
mod sounds;
mod species;
mod species_data;
mod still;
mod studio;
mod studio_ux;
mod style;
mod system_pointer_color;
mod system_pointer_size;
mod system_pointer_speed;
mod theme;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // The picture and check tools run once and stop.
    if let Some(code) = app::run_tools(&args) {
        std::process::exit(code);
    }

    app::run(&args);
}
