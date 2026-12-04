//! Точка входа: инициализация Bevy App, рендерера DX12, камеры и плагина виртуального курсора.
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::window::WindowPlugin;
use ui::cursor::VirtualCursorPlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        present_mode: bevy::window::PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                        backends: Some(Backends::DX12),
                        ..default()
                    })),
                    ..default()
                }),
        )
        .add_plugins(VirtualCursorPlugin)
        .add_systems(Startup, setup_camera)
        .run();
}

mod ui;

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d::default());
}
