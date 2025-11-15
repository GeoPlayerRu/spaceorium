use bevy::prelude::*;

#[derive(Component)]
pub struct Damagable {
    hp: u32,
    max_hp: u32,
}

impl Damagable {
    pub fn new(max_hp: u32) -> Damagable {
        Damagable { max_hp, hp: max_hp }
    }

    pub fn damage(&mut self, amount: u32) {
        self.hp = u32::clamp(self.hp - amount, 0, self.max_hp)
    }
}
