use bevy::prelude::*;
use rand::random_range;

use crate::{
    GameObject,
    collision::Collider,
    projectile::{Projectile, ProjectileSprite},
    ships::Factions,
    velocity::Velocity,
};

#[derive(Component)]
pub struct Gun {
    pub shoot: bool,
    shoot_timer: Timer,
    damage: u32,
    spread_radius: f32,
}

impl Gun {
    pub fn new(damage: u32, spread: f32, firerate: f32) -> Self {
        Self {
            shoot: false,
            shoot_timer: Timer::from_seconds(firerate, TimerMode::Once),
            damage,
            spread_radius: spread,
        }
    }
}

pub fn gun_shooting_system(
    mut commands: Commands,
    time: Res<Time>,
    projectile_sprite: Res<ProjectileSprite>,
    query: Query<(&mut Gun, &Transform, &Factions)>,
) {
    for (mut gun, transform, faction) in query {
        gun.shoot_timer.tick(time.delta());

        if gun.shoot_timer.is_finished() == false || gun.shoot == false {
            continue;
        }

        let mut bullet_transform = transform.clone();
        bullet_transform.rotate_z(random_range(-gun.spread_radius..gun.spread_radius));

        commands.spawn((
            Projectile::new(gun.damage, faction.clone()),
            GameObject,
            bullet_transform,
            Velocity::moving(1024., 0.),
            Collider::new(8.),
            Sprite::from(match faction {
                Factions::EnemyFaction => projectile_sprite.enemy_projectile.clone(),
                Factions::PlayerFaction => projectile_sprite.player_projectile.clone(),
            }),
        ));
        gun.shoot_timer.reset();
    }
}
