use bevy::{prelude::*, window::PrimaryWindow};

use crate::ui::DashboardState;

pub const SCENE_MOCKUP_ASPECT_RATIO: f32 = 1456.0 / 816.0;

#[derive(Clone, Copy, Default)]
pub struct WorldFrame {
    pub visible: bool,
    pub rect_min: Vec2,
    pub rect_size: Vec2,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(
            17.0 / 255.0,
            24.0 / 255.0,
            39.0 / 255.0,
        )))
        .add_systems(Startup, spawn_world)
        .add_systems(Update, layout_world);
    }
}

#[derive(Component)]
struct CityScene;

fn spawn_world(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        Sprite::from_image(assets.load("world/scene_mockup.webp")),
        Transform::default(),
        Visibility::Hidden,
        CityScene,
    ));
}

fn layout_world(
    state: Res<DashboardState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    images: Res<Assets<Image>>,
    mut sprites: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<CityScene>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let frame = state.world;
    let (win_w, win_h) = (window.width(), window.height());
    let to_world = |p: Vec2| Vec2::new(p.x - win_w * 0.5, win_h * 0.5 - p.y);

    for (mut transform, mut sprite, mut visibility) in &mut sprites {
        if !frame.visible || frame.rect_size.x <= 0.0 || frame.rect_size.y <= 0.0 {
            *visibility = Visibility::Hidden;
            continue;
        }

        let Some(image) = images.get(&sprite.image) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let source_size = image.size_f32();
        let source_aspect = source_size.x / source_size.y;
        let frame_aspect = frame.rect_size.x / frame.rect_size.y;
        let size = if frame_aspect > source_aspect {
            Vec2::new(frame.rect_size.y * source_aspect, frame.rect_size.y)
        } else {
            Vec2::new(frame.rect_size.x, frame.rect_size.x / source_aspect)
        };
        let center = frame.rect_min + frame.rect_size * 0.5;
        let world_center = to_world(center);

        sprite.custom_size = Some(size);
        transform.translation = Vec3::new(world_center.x, world_center.y, -5.0);
        *visibility = Visibility::Visible;
    }
}
