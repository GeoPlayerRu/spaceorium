use bevy::prelude::*;

use crate::GameState;

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            calculate_collisions.run_if(in_state(GameState::Game)),
        );
    }
}

#[derive(Component)]
pub struct Collider(pub f32);

impl Collider {
    pub fn new(radius: f32) -> Collider {
        Collider(radius)
    }
}

#[derive(EntityEvent)]
pub struct Collided {
    pub entity: Entity,
    pub with: Entity,
}

fn calculate_collisions(mut commands: Commands, query: Query<(Entity, &Transform, &Collider)>) {
    for (first_entity, first_transform, first_collider) in query {
        for (second_entity, second_transform, second_collider) in query {
            if first_entity == second_entity {
                continue;
            }

            if (second_transform.translation - first_transform.translation).length_squared()
                <= (first_collider.0 + second_collider.0) * (first_collider.0 + second_collider.0)
            {
                commands.trigger(Collided {
                    entity: first_entity,
                    with: second_entity,
                });
            }
        }
    }
}
