use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::reference_blow::ReferenceBlow;
use crate::cards::power_force::{PowerBalance, power_values};
use crate::cards::powers::in_area;
use crate::cards::powers::marks::Mark;
use crate::cards::{CardId, EffectValues, PowerSlot};
use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::rounds::WaveEnemy;
use crate::units::chains::{ChainId, KillChains};
use crate::units::control::{Stunned, renewed, yields_to_control};
use crate::units::damage::{Defenses, DefensesItem, Hit, HitLedger};
use crate::units::kills::{Blow, KillClaim, kill_credit, slain};
use crate::units::troops::TroopHealing;
use crate::units::{Team, Unit};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    pub card: CardId,
    pub copies: u32,
    pub strength: f32,
    pub target: Option<Vec2>,
    pub blow: f32,
    pub values: EffectValues,
    radius: Option<f32>,
}

impl Cast {
    pub fn new(power: PowerSlot, target: Option<Vec2>, blow: f32, balance: &PowerBalance) -> Self {
        let strength = power.strength();
        Self {
            card: power.card,
            copies: power.copies(),
            strength,
            target,
            blow,
            values: power_values(power.card, blow, strength, balance),
            radius: power.area_radius(),
        }
    }

    pub fn center(&self) -> Vec2 {
        self.target.unwrap_or_default()
    }

    pub fn radius(&self) -> Option<f32> {
        self.radius
    }

    pub fn reached(&self, mark: Mark) -> bool {
        mark.reached(self.copies)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct PowerUsed(pub Cast);

pub type PowerTargets<'w, 's> =
    Query<'w, 's, (Entity, &'static Team, &'static Transform, Defenses), With<Unit>>;

#[derive(SystemParam)]
pub struct CastField<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub balance: Res<'w, Balance>,
    pub grid: Res<'w, Grid>,
    pub healing: Res<'w, TroopHealing>,
    pub blow: ReferenceBlow<'w>,
    pub units: PowerTargets<'w, 's>,
    pub enemies: Query<'w, 's, (Option<&'static WaveEnemy>, Option<&'static Stunned>)>,
    pub chains: ResMut<'w, KillChains>,
    pub ledger: HitLedger<'w>,
    pub used: MessageWriter<'w, PowerUsed>,
}

impl CastField<'_, '_> {
    pub fn damage_enemies(
        &mut self,
        center: Vec2,
        radius: f32,
        damage: f32,
        chain: Option<ChainId>,
    ) -> Vec<Struck> {
        damage_enemies_in_area(
            &mut self.commands,
            &mut self.units,
            &mut self.ledger,
            center,
            radius,
            damage,
            chain,
        )
    }

    pub fn damage(&mut self, enemy: Entity, damage: f32) -> bool {
        self.units
            .get_mut(enemy)
            .is_ok_and(|(_, _, _, mut defenses)| {
                suffer_power(
                    &mut self.commands,
                    enemy,
                    &mut defenses,
                    damage,
                    None,
                    &mut self.ledger,
                )
            })
    }

    pub fn stun(&mut self, enemy: Entity, secs: f32) {
        let Ok((spec, stunned)) = self.enemies.get(enemy) else {
            return;
        };
        if yields_to_control(Team::Enemy, spec) {
            self.commands.entity(enemy).insert(renewed(stunned, secs));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struck {
    pub enemy: Entity,
    pub slain: bool,
}

pub fn damage_enemies_in_area(
    commands: &mut Commands,
    units: &mut PowerTargets,
    ledger: &mut HitLedger,
    center: Vec2,
    radius: f32,
    damage: f32,
    chain: Option<ChainId>,
) -> Vec<Struck> {
    let mut struck = Vec::new();
    for (enemy, team, transform, mut defenses) in units.iter_mut() {
        if *team != Team::Enemy || !in_area(center, radius, transform.translation.truncate()) {
            continue;
        }
        let slain = suffer_power(commands, enemy, &mut defenses, damage, chain, ledger);
        struck.push(Struck { enemy, slain });
    }
    struck
}

pub fn suffer_power(
    commands: &mut Commands,
    enemy: Entity,
    defenses: &mut DefensesItem,
    damage: f32,
    chain: Option<ChainId>,
    ledger: &mut HitLedger,
) -> bool {
    let before = *defenses.health;
    defenses.suffer(enemy, Hit::power(damage), ledger);
    let slain = slain(before, *defenses.health);
    if slain {
        commands
            .entity(enemy)
            .insert(KillClaim::new(kill_credit(Blow::Power)).linked(chain));
    }
    slain
}
