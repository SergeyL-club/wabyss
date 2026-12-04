use bevy::{
    prelude::*,
    window::{CursorMoved, CursorOptions, PrimaryWindow},
};

use super::components::{VirtualCursorGrabMode, CursorShape, CursorTextures, VirtualCursor, VirtualCursorNode};

// ШАГ 1: Получаем самую свежую позицию мыши, считаем delta и обновляем VirtualCursor
pub(super) fn get_mouse_delta(
    mut cursor: ResMut<VirtualCursor>,
    mut cursor_moved: MessageReader<CursorMoved>,
    mut last_os_pos: Local<Option<Vec2>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    if !window.focused {
        cursor.initialized = false;
        cursor.delta = Vec2::ZERO;
        *last_os_pos = None;
        cursor_moved.clear();
        return;
    }

    if cursor.grab_mode == VirtualCursorGrabMode::Locked {
        // Заблокированный курсор: всегда в центре, delta считывается напрямую
        cursor_moved.read().last().map(|ev| ev.position);
        let raw_delta = cursor_moved.read().last().map_or(Vec2::ZERO, |ev| ev.position);
        let scale = cursor.sensitivity_scale.clamp(0.0, 1.0);
        cursor.delta = raw_delta * scale;
        cursor.position = Vec2::new(window.width()/2.0, window.height()/2.0);
        return;
    }

    // Берём самое последнее событие CursorMoved за этот кадр (максимальная резкость без лага)
    let Some(os_pos) = cursor_moved
        .read()
        .last()
        .map(|ev| ev.position)
        .or_else(|| window.cursor_position())
    else {
        cursor.delta = Vec2::ZERO;
        return;
    };

    // Первый кадр: привязываем позицию без скачка
    if !cursor.initialized {
        cursor.position = os_pos;
        cursor.delta = Vec2::ZERO;
        cursor.initialized = true;
        *last_os_pos = Some(os_pos);
        return;
    }

    let prev_os = last_os_pos.unwrap_or(os_pos);
    let raw_delta = os_pos - prev_os;
    *last_os_pos = Some(os_pos);

    let scale = cursor.sensitivity_scale.clamp(0.0, 1.0);

    if (scale - 1.0).abs() <= f32::EPSILON {
        // 1:1 с мышью — ставим позицию напрямую без накопления погрешностей
        cursor.delta = os_pos - cursor.position;
        cursor.position = os_pos;
    } else {
        // Режим замедления (0.0..1.0): применяем множитель к дельте
        let scaled_delta = raw_delta * scale;
        let next_pos = Vec2::new(
            (cursor.position.x + scaled_delta.x).clamp(0.0, window.width()),
            (cursor.position.y + scaled_delta.y).clamp(0.0, window.height()),
        );

        cursor.delta = next_pos - cursor.position;
        cursor.position = next_pos;
        *last_os_pos = Some(next_pos);
    }
}

// ШАГ 2: Рендерим UI-курсор
pub(super) fn render_virtual_cursor(
    cursor: Res<VirtualCursor>,
    textures: Res<CursorTextures>,
    mut query: Query<(&mut Node, &mut ImageNode, &mut Visibility), With<VirtualCursorNode>>,
) {
    let Ok((mut node, mut image, mut vis)) = query.single_mut() else {
        return;
    };

    if cursor.grab_mode == VirtualCursorGrabMode::Locked {
        // В locked режиме UI-курсор не отображаем
        *vis = Visibility::Hidden;
        return;
    }

    match cursor.shape {
        CursorShape::Hidden => {
            *vis = Visibility::Hidden;
        }
        CursorShape::Default => {
            *vis = Visibility::Visible;
            image.image = textures.arrow.clone();
            node.width = Val::Px(24.0);
            node.height = Val::Px(24.0);
            node.left = Val::Px(cursor.position.x);
            node.top = Val::Px(cursor.position.y);
        }
    }
}

// ШАГ 3: Скрываем аппаратный курсор и держим его в синхроне с cursor.position
pub(super) fn sync_hardware_cursor(
    cursor: Res<VirtualCursor>,
    mut windows: Query<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let Ok((mut window, mut cursor_options)) = windows.single_mut() else {
        return;
    };

    if !window.focused {
        if !cursor_options.visible {
            cursor_options.visible = true;
        }
        cursor_options.grab_mode = bevy::window::CursorGrabMode::None;
        return;
    }

    if cursor.grab_mode == VirtualCursorGrabMode::Locked {
        // Заблокированный курсор: не показываем, grab в центре
        if cursor_options.grab_mode != bevy::window::CursorGrabMode::Locked {
            cursor_options.grab_mode = bevy::window::CursorGrabMode::Locked;
        }
        if cursor_options.visible {
            cursor_options.visible = false;
        }
        return;
    }

    // Свободный режим: показываем курсор, grab отключаем
    if !cursor_options.visible {
        cursor_options.visible = true;
    }
    if cursor_options.grab_mode != bevy::window::CursorGrabMode::None {
        cursor_options.grab_mode = bevy::window::CursorGrabMode::None;
    }

    if cursor.initialized
        && cursor.sensitivity_scale < 1.0
        && cursor.delta.length_squared() > f32::EPSILON
    {
        window.set_cursor_position(Some(cursor.position));
    }
}
