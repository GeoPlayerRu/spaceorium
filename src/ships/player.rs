use crate::{
    GameObject, GameState,
    collision::Collider,
    damagable::{Damagable, DamageableKilled},
    ships::{Factions, enemy::Enemy, gun::Gun},
    velocity::Velocity,
};
use bevy::prelude::*;

#[derive(Component)]
#[require(Velocity)]
pub struct PlayerMovement {
    acceleration: f32,
    deceleration: f32,
    stop_epsilon: f32,
}

pub fn spawn_player(commands: &mut Commands, sprite: Handle<Image>, at: Vec2) {
    commands.spawn((
        PlayerMovement {
            acceleration: 100.,
            deceleration: 300.,
            stop_epsilon: 50.,
        },
        Gun::new(20, f32::to_radians(7.), 0.2),
        Collider::new(8.),
        Sprite::from(sprite),
        Transform::from_xyz(at.x, at.y, 0.),
        Factions::PlayerFaction,
        Damagable::new(150),
        GameObject,
    ));
}

pub(super) fn player_movement_system(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Single<(&mut Velocity, &PlayerMovement)>,
) {
    let (mut velocity, player) = query.into_inner();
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

    if movement_factor > 0. {
        if velocity.linear_speed >= 0. {
            velocity.linear_speed = (velocity.linear_speed
                + player.acceleration * time.delta_secs())
            .clamp(-velocity.max_linear_speed, velocity.max_linear_speed);
        } else {
            velocity.linear_speed = (velocity.linear_speed
                + player.deceleration * time.delta_secs())
            .clamp(-velocity.max_linear_speed, velocity.max_linear_speed);

            if velocity.linear_speed > -player.stop_epsilon {
                velocity.linear_speed = 0.;
            }
        }
    }
    if movement_factor < 0. {
        if velocity.linear_speed <= 0. {
            velocity.linear_speed = (velocity.linear_speed
                - player.acceleration * time.delta_secs())
            .clamp(-velocity.max_linear_speed, velocity.max_linear_speed);
        } else {
            velocity.linear_speed = (velocity.linear_speed
                - player.deceleration * time.delta_secs())
            .clamp(-velocity.max_linear_speed, velocity.max_linear_speed);

            if velocity.linear_speed < player.stop_epsilon {
                velocity.linear_speed = 0.;
            }
        }
    }

    velocity.rotation_speed = rotation_factor * velocity.max_rotation_speed;
}

pub fn player_shooting_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Single<&mut Gun, (With<PlayerMovement>, Without<Enemy>)>,
) {
    let mut gun = query.into_inner();
    gun.shoot = keyboard_input.pressed(KeyCode::Space);
}

pub fn player_death_observer(killed: On<DamageableKilled>, mut commands: Commands) {
    let Some(faction) = killed.killed_faction else {
        return;
    };

    if faction == Factions::PlayerFaction {
        commands.set_state(GameState::Gameover);
        return;
    }
}
