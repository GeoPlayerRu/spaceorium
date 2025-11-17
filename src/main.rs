use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::window::WindowResolution;

use crate::asteroid::AsteroidPlugin;
use crate::collision::CollisionPlugin;
use crate::damagable::DamagablePlugin;
use crate::projectile::ProjectilePlugin;
use crate::score::ScorePlugin;
use crate::ships::ShipsPlugin;
use crate::ui::UIPlugin;
use crate::velocity::VelocityPlugin;

mod asteroid;
mod collision;
mod damagable;
mod projectile;
mod score;
mod ships;
mod ui;
mod velocity;

const FIRST_CORNER_X: f32 = -512.;
const FIRST_CORNER_Y: f32 = -512.;
const SECOND_CORNER_X: f32 = 512.;
const SECOND_CORNER_Y: f32 = 512.;

#[derive(States, Debug, Clone, Hash, PartialEq, Eq)]
pub enum GameState {
    InMenu,
    Game,
    Gameover,
}

#[derive(Component)]
pub struct GameObject;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
        .init_resource::<InputFocus>()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(
                            (FIRST_CORNER_X.abs() + SECOND_CORNER_X.abs()) as u32,
                            (FIRST_CORNER_Y.abs() + SECOND_CORNER_Y.abs()) as u32,
                        )
                        .with_scale_factor_override(1.0),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .insert_state(GameState::InMenu)
        .add_plugins((
            VelocityPlugin,
            CollisionPlugin,
            ShipsPlugin,
            DamagablePlugin,
            ProjectilePlugin,
            AsteroidPlugin,
            UIPlugin,
            ScorePlugin,
        ))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(OnExit(GameState::Game), cleanup_gameobjects)
        .run();
}

pub fn cleanup_gameobjects(mut commands: Commands, query: Query<Entity, With<GameObject>>) {
    for entity in query {
        let Ok(mut interface) = commands.get_entity(entity) else {
            continue;
        };

        interface.despawn();
    }
}
