use bevy::prelude::*;
use rand::{prelude::*, rng};

use crate::{
    FIRST_CORNER_X, FIRST_CORNER_Y, GameObject, GameState, SECOND_CORNER_X, SECOND_CORNER_Y,
    collision::{Collided, Collider},
    damagable::Damagable,
    projectile::Projectile,
    velocity::Velocity,
};

const ASTEROID_BUMP_STRENGTH: f32 = 10.0;

pub struct AsteroidPlugin;

impl Plugin for AsteroidPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), setup_asteroids)
            .add_systems(
                FixedUpdate,
                rotate_asteroid.run_if(in_state(GameState::Game)),
            );
    }
}

#[derive(Component)]
pub struct Asteroid(f32);

pub fn setup_asteroids(mut commands: Commands, asset_server: Res<AssetServer>) {
    let sprite1: Handle<Image> = asset_server.load("asteroid.png");
    let sprite2: Handle<Image> = asset_server.load("asteroid2.png");
    let mut random = rng();

    for _ in 0..50 {
        let position = Vec3::new(
            random.random_range(FIRST_CORNER_X..SECOND_CORNER_X),
            random.random_range(FIRST_CORNER_Y..SECOND_CORNER_Y),
            0.,
        );
        let sprite = if random.random_bool(0.5) {
            sprite1.clone()
        } else {
            sprite2.clone()
        };
        let tau = f64::to_radians(360.);
        let rotation = random.random_range((-tau)..tau) as f32;

        commands
            .spawn((
                Asteroid(rotation),
                Sprite::from(sprite),
                Transform::from_translation(position),
                Collider::new(8.),
                Damagable::new(200),
                GameObject,
            ))
            .observe(bump);
    }
}

pub fn rotate_asteroid(time: Res<Time>, query: Query<(&mut Transform, &Asteroid)>) {
    for (mut transform, asteroid) in query {
        transform.rotate_z(asteroid.0 * time.delta_secs());
    }
}

pub fn bump(
    collision: On<Collided>,
    asteroid_query: Query<&Transform, (With<Asteroid>, Without<Projectile>)>,
    mut collision_query: Query<
        (&mut Transform, Option<&Velocity>),
        (Without<Asteroid>, Without<Projectile>),
    >,
    time: Res<Time>,
) {
    let Ok(asteroid_transform) = asteroid_query.get(collision.entity) else {
        return;
    };
    let Ok((mut collided_transform, velocity_option)) = collision_query.get_mut(collision.with)
    else {
        return;
    };
    let identity = Velocity::identity();
    let velocity = velocity_option.unwrap_or(&identity);

    let dir_to_asteroid = asteroid_transform.translation - collided_transform.translation;
    let collided_direction = collided_transform.rotation * Vec3::X;
    let collided_side = collided_transform.rotation * Vec3::Y;

    let angle_to_direction = collided_direction.angle_between(-dir_to_asteroid);
    let proporiton = velocity.linear_speed / velocity.max_linear_speed;

    collided_transform.rotate_z(
        angle_to_direction
            * time.delta_secs()
            * ASTEROID_BUMP_STRENGTH
            * collided_side.dot(-dir_to_asteroid).signum()
            * proporiton,
    );
}
