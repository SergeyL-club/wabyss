use bevy::prelude::*;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CursorShape {
    #[default]
    Default,
    Hidden,
}

/// Единый ресурс управления виртуальным курсором во всем приложении
#[derive(Resource, Debug)]
pub struct VirtualCursor {
    pub position: Vec2,
    pub delta: Vec2,
    /// Множитель чувствительности от 0.0 до 1.0 (1.0 = полная системная скорость, 0.1 = замедление в 10 раз)
    pub sensitivity_scale: f32,
    pub shape: CursorShape,
    pub(super) initialized: bool,
}

impl Default for VirtualCursor {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            delta: Vec2::ZERO,
            sensitivity_scale: 1.0,
            shape: CursorShape::Default,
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
}

#[derive(Resource)]
pub(super) struct CursorTextures {
    pub arrow: Handle<Image>,
}

#[derive(Component)]
pub(super) struct VirtualCursorNode;
