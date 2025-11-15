use bevy::prelude::*;

use crate::{collision::Collider, damagable::Damagable, movable::Movable, ships::Factions};

#[derive(Component)]
pub struct Enemy;

pub fn spawn_enemy(commands: &mut Commands, sprite: Handle<Image>, at: Vec2) {
    commands.spawn((
        Enemy,
        Collider::new(8.),
        Movable::new(500., f32::to_radians(360.)),
        Sprite::from(sprite),
        Transform::from_xyz(at.x, at.y, 0.),
        Damagable::new(10),
        Factions::EnemyFaction,
    ));
}
