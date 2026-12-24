use std::collections::HashSet;

use bevy::prelude::*;

use crate::board::influence::{TroopRevived, UpgradeBoost, revive_fallen_troops};
use crate::board::millstone::TroopGround;
use crate::board::muster::TroopStrength;
use crate::board::squads::SquadMember;
use crate::cards::CardId;
use crate::cards::powers::PowerUsed;
use crate::cards::powers::marks::Mark;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::{RunPhase, conclude_battle};
use crate::units::combat::{Health, despawn_dead};
use crate::units::decree_effects::raise_living_walls;
use crate::units::troops::TroopHealing;
use crate::units::turncoats::Turncoat;
use crate::units::{Team, Unit, UnitKind, spawn_player_unit};

const RETURNING_HEALTH_SHARE: f32 = 0.5;

pub struct CasualtiesPlugin;

impl Plugin for CasualtiesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Casualties>()
            .add_systems(OnEnter(RunPhase::Battle), forget_casualties)
            .add_systems(OnExit(RunPhase::Battle), forget_casualties)
            .add_systems(
                FixedUpdate,
                halve_returned_health
                    .after(raise_living_walls)
                    .before(GameSet::Ai),
            )
            .add_systems(
                FixedUpdate,
                (
                    bring_back_the_fallen.before(conclude_battle),
                    note_casualties.before(despawn_dead),
                )
                    .chain()
                    .after(revive_fallen_troops)
                    .in_set(GameSet::Cleanup),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Casualty {
    kind: UnitKind,
    position: Vec2,
    member: SquadMember,
    boost: UpgradeBoost,
    strength: Option<TroopStrength>,
    max_health: f32,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
struct Casualties(Vec<Casualty>);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct BroughtBack {
    max_health: f32,
}

impl BroughtBack {
    fn health(self) -> Health {
        Health {
            current: self.max_health * RETURNING_HEALTH_SHARE,
            max: self.max_health,
        }
    }
}

fn forget_casualties(mut casualties: ResMut<Casualties>) {
    casualties.0.clear();
}

type Fighter<'a> = (
    Entity,
    &'a UnitKind,
    &'a Transform,
    &'a Health,
    &'a SquadMember,
    Option<&'a UpgradeBoost>,
    Option<&'a TroopStrength>,
);

fn note_casualties(
    mut casualties: ResMut<Casualties>,
    mut ground: MessageReader<TroopGround>,
    troops: Query<Fighter, Without<BroughtBack>>,
) {
    let ground: HashSet<Entity> = ground.read().map(|ground| ground.troop).collect();
    for (entity, kind, transform, health, member, boost, strength) in &troops {
        if !health.is_dead() || ground.contains(&entity) {
            continue;
        }
        casualties.0.push(Casualty {
            kind: *kind,
            position: transform.translation.truncate(),
            member: *member,
            boost: boost.copied().unwrap_or_default(),
            strength: strength.copied(),
            max_health: health.max,
        });
    }
}

fn calls_the_fallen(PowerUsed(cast): &PowerUsed) -> bool {
    cast.card == CardId::DivineHeal && cast.reached(Mark::Twentieth)
}

fn bring_back_the_fallen(
    mut commands: Commands,
    mut used: MessageReader<PowerUsed>,
    balance: Res<Balance>,
    healing: Res<TroopHealing>,
    mut casualties: ResMut<Casualties>,
    allies: Query<(&Team, &Health), (With<Unit>, Without<Turncoat>)>,
    mut revivals: MessageWriter<TroopRevived>,
) {
    let calls = used.read().filter(|used| calls_the_fallen(used)).count();
    if calls == 0 || healing.is_halted() {
        return;
    }
    let standing = allies
        .iter()
        .filter(|(team, health)| **team == Team::Player && !health.is_dead())
        .count();
    let room = (balance.limits.max_allied_troops as usize).saturating_sub(standing);
    let returning = room.min(casualties.0.len());
    for casualty in casualties.0.drain(..returning) {
        let Casualty {
            kind,
            position,
            member,
            boost,
            strength,
            max_health,
        } = casualty;
        let back = BroughtBack { max_health };
        let entity = spawn_player_unit(&mut commands, kind, position);
        let mut troop = commands.entity(entity);
        troop.insert((member, boost, back, back.health()));
        if let Some(strength) = strength {
            troop.insert(strength);
        }
        revivals.write(TroopRevived { entity, position });
    }
}

fn halve_returned_health(mut returned: Query<(&BroughtBack, &mut Health), Added<BroughtBack>>) {
    for (back, mut health) in &mut returned {
        *health = back.health();
    }
}
