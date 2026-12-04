//! Создание UI-узла курсора и генерация текстуры стрелки пиксельно.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::components::{CursorTextures, VirtualCursorNode};

pub(super) fn setup_virtual_cursor(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let arrow_tex = create_arrow_cursor_texture(&mut images);

    commands.spawn((
        ImageNode::new(arrow_tex.clone()),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(24.0),
            height: Val::Px(24.0),
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            ..default()
        },
        ZIndex(1000),
        Pickable::IGNORE,
        VirtualCursorNode,
    ));

    commands.insert_resource(CursorTextures {
        arrow: arrow_tex,
    });
}

fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let ap = p - a;
    let t = (ap.dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn point_in_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let d1 = (p.x - b.x) * (a.y - b.y) - (a.x - b.x) * (p.y - b.y);
    let d2 = (p.x - c.x) * (b.y - c.y) - (b.x - c.x) * (p.y - c.y);
    let d3 = (p.x - a.x) * (c.y - a.y) - (c.x - a.x) * (p.y - a.y);
    let has_neg = (d1 < 0.0) || (d2 < 0.0) || (d3 < 0.0);
    let has_pos = (d1 > 0.0) || (d2 > 0.0) || (d3 > 0.0);
    !(has_neg && has_pos)
}

fn create_arrow_cursor_texture(images: &mut Assets<Image>) -> Handle<Image> {
    let size = 48u32;
    let mut data = vec![0u8; (size * size * 4) as usize];

    let tip = Vec2::new(3.0, 3.0);
    let bottom = Vec2::new(3.0, 36.0);
    let right = Vec2::new(27.0, 27.0);

    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let inside = point_in_triangle(p, tip, bottom, right);
            let edge_dist = dist_to_segment(p, tip, bottom)
                .min(dist_to_segment(p, bottom, right))
                .min(dist_to_segment(p, right, tip));

            let idx = ((y * size + x) * 4) as usize;
            if inside {
                if edge_dist < 2.2 {
                    data[idx] = 20;
                    data[idx + 1] = 22;
                    data[idx + 2] = 28;
                    data[idx + 3] = 255;
                } else {
                    data[idx] = 255;
                    data[idx + 1] = 255;
                    data[idx + 2] = 255;
                    data[idx + 3] = 255;
                }
            } else if edge_dist < 2.8 {
                let alpha = ((2.8 - edge_dist) / 1.2).clamp(0.0, 1.0);
                data[idx] = 20;
                data[idx + 1] = 22;
                data[idx + 2] = 28;
                data[idx + 3] = (alpha * 255.0) as u8;
            }
        }
    }

    images.add(Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ))
}
