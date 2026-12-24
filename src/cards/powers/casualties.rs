use std::collections::HashSet;

use bevy::prelude::*;

use crate::board::archery_doctrines::PrizeHunter;
use crate::board::barracks_doctrines::LastBreath;
use crate::board::influence::{TroopRevived, UpgradeBoost, revive_fallen_troops};
use crate::board::lancery_doctrines::Trail;
use crate::board::millstone::TroopGround;
use crate::board::muster::TroopStrength;
use crate::board::specializations::ChargeAttack;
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
                keep_the_battle_state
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
struct BattleState {
    max_health: f32,
    prize: Option<PrizeHunter>,
    charge: Option<ChargeAttack>,
    trail: Option<Trail>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Casualty {
    kind: UnitKind,
    position: Vec2,
    member: SquadMember,
    boost: UpgradeBoost,
    strength: Option<TroopStrength>,
    state: BattleState,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
struct Casualties {
    fallen: Vec<Casualty>,
    sacrificed: HashSet<Entity>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct BroughtBack(BattleState);

impl BroughtBack {
    fn health(self) -> Health {
        let max = self.0.max_health;
        Health {
            current: max * RETURNING_HEALTH_SHARE,
            max,
        }
    }
}

fn forget_casualties(mut casualties: ResMut<Casualties>) {
    *casualties = Casualties::default();
}

type Fighter<'a> = (
    Entity,
    &'a UnitKind,
    &'a Transform,
    &'a Health,
    &'a SquadMember,
    Option<&'a UpgradeBoost>,
    Option<&'a TroopStrength>,
    Option<&'a PrizeHunter>,
    Option<&'a ChargeAttack>,
    Option<&'a Trail>,
);

fn note_casualties(
    mut casualties: ResMut<Casualties>,
    mut ground: MessageReader<TroopGround>,
    mut revivals: MessageReader<TroopRevived>,
    troops: Query<Fighter, Without<BroughtBack>>,
) {
    let taken = ground.read().map(|ground| ground.troop);
    casualties.sacrificed.extend(taken);
    for revival in revivals.read() {
        casualties.sacrificed.remove(&revival.entity);
    }
    for (entity, kind, transform, health, member, boost, strength, prize, charge, trail) in &troops
    {
        if !health.is_dead() || casualties.sacrificed.contains(&entity) {
            continue;
        }
        casualties.fallen.push(Casualty {
            kind: *kind,
            position: transform.translation.truncate(),
            member: *member,
            boost: boost.copied().unwrap_or_default(),
            strength: strength.copied(),
            state: BattleState {
                max_health: health.max,
                prize: prize.copied(),
                charge: charge.copied(),
                trail: trail.copied(),
            },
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
    let returning = room.min(casualties.fallen.len());
    for casualty in casualties.fallen.drain(..returning) {
        let Casualty {
            kind,
            position,
            member,
            boost,
            strength,
            state,
        } = casualty;
        let back = BroughtBack(state);
        let entity = spawn_player_unit(&mut commands, kind, position);
        let mut troop = commands.entity(entity);
        troop.insert((member, boost, back, back.health()));
        if let Some(strength) = strength {
            troop.insert(strength);
        }
        revivals.write(TroopRevived { entity, position });
    }
}

type Returned<'a> = (
    Entity,
    &'a BroughtBack,
    &'a mut Health,
    Option<&'a mut PrizeHunter>,
    Option<&'a mut ChargeAttack>,
    Option<&'a mut Trail>,
);

fn keep_the_battle_state(
    mut commands: Commands,
    mut returned: Query<Returned, Added<BroughtBack>>,
) {
    for (entity, back, mut health, prize, charge, trail) in &mut returned {
        *health = back.health();
        if let Some((mut prize, before)) = prize.zip(back.0.prize) {
            *prize = before;
        }
        if let Some((mut charge, before)) = charge.zip(back.0.charge) {
            *charge = before;
        }
        if let Some((mut trail, before)) = trail.zip(back.0.trail) {
            *trail = before;
        }
        commands.entity(entity).remove::<LastBreath>();
    }
}
