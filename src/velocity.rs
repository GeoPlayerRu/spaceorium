use bevy::prelude::*;
use std::default::Default;

use crate::{FIRST_CORNER_X, FIRST_CORNER_Y, GameState, SECOND_CORNER_X, SECOND_CORNER_Y};

pub struct VelocityPlugin;

impl Plugin for VelocityPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(60.0))
            .add_systems(
                FixedUpdate,
                movement_system.run_if(in_state(GameState::Game)),
            );
    }
}

#[derive(Component)]
pub struct Velocity {
    pub linear_speed: f32,
    pub rotation_speed: f32,
    pub max_linear_speed: f32,
    pub max_rotation_speed: f32,
}

impl Velocity {
    pub fn new(
        linear_speed: f32,
        rotation_speed: f32,
        max_linear_speed: f32,
        max_rotation_speed: f32,
    ) -> Velocity {
        Velocity {
            linear_speed,
            rotation_speed,
            max_linear_speed: max_linear_speed,
            max_rotation_speed: max_rotation_speed,
        }
    }
    pub fn stopped(max_linear_speed: f32, max_rotation_speed: f32) -> Velocity {
        Velocity {
            linear_speed: 0.,
            rotation_speed: 0.,
            max_linear_speed: max_linear_speed,
            max_rotation_speed: max_rotation_speed,
        }
    }
    pub fn moving(max_linear_speed: f32, max_rotation_speed: f32) -> Velocity {
        Velocity {
            linear_speed: max_linear_speed,
            rotation_speed: 0.,
            max_linear_speed: max_linear_speed,
            max_rotation_speed: max_rotation_speed,
        }
    }
    pub fn identity() -> Velocity {
        Velocity {
            linear_speed: 1.,
            rotation_speed: 1.,
            max_linear_speed: 1.0,
            max_rotation_speed: 1.0,
        }
    }
}

impl Default for Velocity {
    fn default() -> Self {
        Self {
            linear_speed: 0.,
            rotation_speed: 0.,
            max_linear_speed: 512.,
            max_rotation_speed: f32::to_radians(360.),
        }
    }
}

fn movement_system(time: Res<Time>, query: Query<(&Velocity, &mut Transform)>) {
    for (movable, mut transform) in query {
        transform.rotate_z(movable.rotation_speed * time.delta_secs());
        let movement_direction = transform.rotation * Vec3::X;
        let movement_distance = movable.linear_speed * time.delta_secs();
        let translation_delta = movement_direction * movement_distance;

        transform.translation += translation_delta;

        //TODO: Loop on bounds
        if transform.translation.x < FIRST_CORNER_X {
            transform.translation.x += SECOND_CORNER_X * 2.;
        }
        if transform.translation.y < FIRST_CORNER_Y {
            transform.translation.y += SECOND_CORNER_Y * 2.;
        }
        if transform.translation.x > SECOND_CORNER_X {
            transform.translation.x += FIRST_CORNER_X * 2.;
        }
        if transform.translation.y > SECOND_CORNER_Y {
            transform.translation.y += FIRST_CORNER_X * 2.;
        }
    }
}
