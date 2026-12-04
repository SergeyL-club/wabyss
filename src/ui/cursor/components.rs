//! Типы и ресурсы виртуального курсора: VirtualCursor, CursorShape, VirtualCursorGrabMode, текстуры.
use bevy::prelude::*;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CursorShape {
    #[default]
    Default,
    Hidden,
}

/// Режим работы курсора (для управления от первого лица)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VirtualCursorGrabMode {
    /// Курсор двигается по экрану
    #[default]
    None,
    /// Курсор заблокирован в центре, считывается только delta
    Locked,
}

/// Единый ресурс управления виртуальным курсором во всем приложении
#[derive(Resource, Debug)]
pub struct VirtualCursor {
    pub position: Vec2,
    pub delta: Vec2,
    /// Множитель чувствительности от 0.0 до 1.0 (1.0 = полная системная скорость, 0.1 = замедление в 10 раз)
    pub sensitivity_scale: f32,
    pub shape: CursorShape,
    pub grab_mode: VirtualCursorGrabMode,
    pub(super) initialized: bool,
}

impl Default for VirtualCursor {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            delta: Vec2::ZERO,
            sensitivity_scale: 1.0,
            shape: CursorShape::Default,
            grab_mode: VirtualCursorGrabMode::None,
            initialized: false,
        }
    }
}

#[allow(dead_code)]
impl VirtualCursor {
    /// Задает множитель скорости курсора в диапазоне [0.0, 1.0]
    pub fn set_sensitivity_scale(&mut self, scale: f32) {
        self.sensitivity_scale = scale.clamp(0.0, 1.0);
    }

    /// Возвращает стандартную скорость (1.0)
    pub fn reset_sensitivity(&mut self) {
        self.sensitivity_scale = 1.0;
    }

    /// Включает/выключает заблокированный курсор (для управления от первого лица)
    pub fn set_grab_mode(&mut self, mode: VirtualCursorGrabMode) {
        self.grab_mode = mode;
    }

    /// Заблокировать курсор в центре экрана
    pub fn lock_cursor(&mut self) {
        self.grab_mode = VirtualCursorGrabMode::Locked;
    }

    /// Освободить курсор
    pub fn unlock_cursor(&mut self) {
        self.grab_mode = VirtualCursorGrabMode::None;
    }

    /// Переключить курсор (locked → none → locked)
    pub fn toggle_cursor(&mut self) {
        if self.grab_mode == VirtualCursorGrabMode::Locked {
            self.grab_mode = VirtualCursorGrabMode::None;
        } else {
            self.grab_mode = VirtualCursorGrabMode::Locked;
        }
    }
}

#[derive(Resource)]
pub(super) struct CursorTextures {
    pub arrow: Handle<Image>,
}

#[derive(Component)]
pub(super) struct VirtualCursorNode;
