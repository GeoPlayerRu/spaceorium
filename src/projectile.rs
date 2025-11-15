use bevy::prelude::*;

use crate::{
    collision::{Collided, Collider},
    damagable::Damagable,
    ships::Factions,
};

#[derive(Component)]
pub struct Projectile {
    damage: u32,
    faction: Factions,
}

impl Projectile {
    pub fn new(damage: u32, faction: Factions) -> Projectile {
        Projectile { damage, faction }
    }
}

pub fn spawn_projectile(
    commands: &mut Commands,
    sprite: Handle<Image>,
    damage: u32,
    faction: Factions,
) {
    commands
        .spawn((
            Projectile::new(damage, faction),
            Sprite::from(sprite),
            Collider::new(8.),
            Transform::from_xyz(0., 0., 0.),
        ))
        .observe(observe_collision);
}
pub fn observe_collision(
    collision: On<Collided>,
    mut commands: Commands,
    projectile_query: Query<&Projectile>,
    mut collision_query: Query<(&mut Damagable, &Factions)>,
) {
    let Ok(projectile) = projectile_query.get(collision.entity) else {
        return;
    };
    let Ok((mut collided, faction)) = collision_query.get_mut(collision.with) else {
        return;
    };
    if projectile.faction.can_damage(faction) == false {
        return;
    }

    collided.damage(projectile.damage);
    commands.get_entity(collision.entity).unwrap().despawn();
}
