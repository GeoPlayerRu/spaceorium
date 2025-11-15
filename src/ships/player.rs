use crate::{collision::Collider, damagable::Damagable, ships::Factions, velocity::Velocity};
use bevy::prelude::*;

#[derive(Component)]
#[require(Velocity, Damagable)]
pub struct Player {
    pub(super) acceleration: f32,
}

pub fn spawn_player(commands: &mut Commands, sprite: Handle<Image>, at: Vec2) {
    commands.spawn((
        Player { acceleration: 100. },
        Collider::new(8.),
        Sprite::from(sprite),
        Transform::from_xyz(at.x, at.y, 0.),
        Factions::PlayerFaction,
    ));
}

pub(super) fn player_movement_system(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Single<(&mut Velocity, &Player)>,
) {
    let (mut movable, player) = query.into_inner();
    let mut movement_factor = 0.0;
    let mut rotation_factor = 0.0;

    if keyboard_input.pressed(KeyCode::ArrowLeft) {
        rotation_factor += 1.0;
    }

    if keyboard_input.pressed(KeyCode::ArrowRight) {
        rotation_factor -= 1.0;
    }

    if keyboard_input.pressed(KeyCode::ArrowUp) {
        movement_factor += 1.0;
    }
    if keyboard_input.pressed(KeyCode::ArrowDown) {
        movement_factor -= 1.0;
    }

    movable.linear_speed += (movement_factor * player.acceleration * time.delta_secs())
        .clamp(-movable.max_linear_speed, movable.max_linear_speed);
    movable.rotation_speed = rotation_factor * movable.max_rotation_speed;
}
