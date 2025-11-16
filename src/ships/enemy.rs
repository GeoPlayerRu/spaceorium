use bevy::prelude::*;

use crate::{
    collision::Collider,
    damagable::Damagable,
    ships::{Factions, gun::Gun},
    velocity::Velocity,
};

#[derive(Component)]
pub struct Enemy;

pub fn spawn_enemy(commands: &mut Commands, sprite: Handle<Image>, at: Vec2) {
    commands.spawn((
        Enemy,
        Gun::new(5, f32::to_radians(15.), 0.2),
        Collider::new(8.),
        Velocity::stopped(500., f32::to_radians(360.)),
        Sprite::from(sprite),
        Transform::from_xyz(at.x, at.y, 0.),
        Damagable::new(100),
        Factions::EnemyFaction,
    ));
}
