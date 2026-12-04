//! Плагин VirtualCursorPlugin: регистрация ресурсов и систем виртуального курсора.
mod components;
mod systems;
mod view;

use bevy::{input::InputSystems, prelude::*, ui::UiSystems};

#[allow(unused_imports)]
pub use components::{VirtualCursorGrabMode, CursorShape, VirtualCursor};

pub struct VirtualCursorPlugin;

impl Plugin for VirtualCursorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VirtualCursor>()
            .add_systems(Startup, view::setup_virtual_cursor)
            // Самое начало кадра (после сбора ввода ОС)
            .add_systems(First, systems::get_mouse_delta.after(InputSystems))
            // Самый конец кадра (после раскладки UI, прямо перед отрисовкой)
            .add_systems(
                PostUpdate,
                (
                    systems::render_virtual_cursor,
                    systems::sync_hardware_cursor,
                )
                    .chain()
                    .after(UiSystems::Layout),
            );
    }
}
