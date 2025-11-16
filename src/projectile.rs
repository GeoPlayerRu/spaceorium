use bevy::prelude::*;

use crate::{
    GameState,
    collision::{Collided, Collider},
    damagable::Damagable,
    ships::Factions,
    velocity::Velocity,
};

#[derive(Component)]
pub struct Projectile {
    damage: u32,
    faction: Factions,
    despawn_countdown: Timer,
}

#[derive(Resource)]
pub struct ProjectileSprite(Handle<Image>);

pub struct ProjectilePlugin;

impl Projectile {
    pub fn new(damage: u32, faction: Factions) -> Projectile {
        Projectile {
            damage,
            faction,
            despawn_countdown: Timer::from_seconds(20., TimerMode::Once),
        }
    }
}

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), projectile_startup)
            .add_systems(
                FixedPreUpdate,
                projectile_despawn_countdown.run_if(in_state(GameState::Game)),
            );
    }
}

pub fn projectile_startup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(ProjectileSprite(asset_server.load("projectile.png")));
}

pub fn projectile_despawn_countdown(
    mut commands: Commands,
    time: Res<Time>,
    query: Query<(Entity, &mut Projectile)>,
) {
    for (entity, mut projectile) in query {
        projectile.despawn_countdown.tick(time.delta());
        if projectile.despawn_countdown.is_finished() {
            commands.get_entity(entity).unwrap().despawn();
        }
    }
}

pub fn spawn_projectile(
    commands: &mut Commands,
    sprite: Res<ProjectileSprite>,
    transform: Transform,
    damage: u32,
    faction: Factions,
) {
    commands
        .spawn((
            Projectile::new(damage, faction),
            Sprite::from(sprite.0.clone()),
            Collider::new(8.),
            transform,
            Velocity::moving(1024.0, 0.0),
        ))
        .observe(observe_collision);
}

pub fn observe_collision(
    collision: On<Collided>,
    mut commands: Commands,
    projectile_query: Query<&Projectile>,
    mut damagable_query: Query<(&mut Damagable, Option<&Factions>)>,
) {
    let Ok(projectile) = projectile_query.get(collision.entity) else {
        return;
    };
    let Ok((mut collided, faction)) = damagable_query.get_mut(collision.with) else {
        return;
    };
    if let Some(f) = faction
        && projectile.faction.can_damage(f) == false
    {
        return;
    }

    collided.damage(projectile.damage);
    commands.get_entity(collision.entity).unwrap().despawn();
}
