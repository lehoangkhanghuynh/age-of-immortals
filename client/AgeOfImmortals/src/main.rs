mod api;
mod config;
mod models;
mod ui;
mod world;

use bevy::{prelude::*, window::WindowResolution};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let api_channels = api::start_worker()?;

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: "Assets".into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Age of Immortals".into(),
                        resolution: WindowResolution::new(1100, 760),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(EguiPlugin::default())
        .add_plugins(world::WorldPlugin)
        .insert_resource(api_channels)
        .init_resource::<ui::DashboardState>()
        .add_systems(Startup, setup_camera)
        .add_systems(Update, ui::receive_api_responses)
        .add_systems(EguiPrimaryContextPass, ui::draw_dashboard)
        .run();

    Ok(())
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
