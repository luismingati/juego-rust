use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::buildings::Constructing;
use crate::buildings::repair::Repairing;
use crate::core::orders::ActiveOrder;
use crate::economy::Gathering;
use crate::ui::hud::HudBadgeSlot;
use crate::ui::kit::{Tone, avatar_path, bold_text, kit_button, set_display, set_text};
use crate::units::selection::{Selected, WorldInput};
use crate::units::shelter::{SeekingShelter, Sheltered};
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::camera::{MainCamera, clamp_to_map};
use crate::world::map::map_half_size;

pub struct IdlePawnsPlugin;

impl Plugin for IdlePawnsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IdlePawns>()
            .add_observer(press_idle_badge)
            .add_systems(PostStartup, spawn_idle_badge)
            .add_systems(
                Update,
                (track_idle_pawns, jump_to_idle_pawn_on_key)
                    .chain()
                    .before(WorldInput),
            )
            .add_systems(Update, refresh_idle_badge.after(track_idle_pawns));
    }
}

pub const NEXT_IDLE_KEY: KeyCode = KeyCode::Period;
const BADGE_AVATAR: u32 = 5;
const BADGE_HEIGHT: f32 = 36.0;
const BADGE_AVATAR_SIZE: f32 = 26.0;

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct IdlePawns {
    pub list: Vec<Entity>,
    pub last: Option<Entity>,
}

#[derive(Component)]
struct IdleBadge;

#[derive(Component)]
struct IdleBadgeLabel;

pub fn idle_label(count: usize) -> String {
    if count == 1 {
        "1 peão parado".to_owned()
    } else {
        format!("{count} peões parados")
    }
}

pub fn next_idle(idle: &[Entity], last: Option<Entity>) -> Option<Entity> {
    let after = last.and_then(|last| idle.iter().position(|e| *e == last));
    match after {
        Some(index) => idle.get((index + 1) % idle.len()).copied(),
        None => idle.first().copied(),
    }
}

type IdlePawnQuery<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static UnitKind, &'static Team),
    (
        With<Unit>,
        Without<Gathering>,
        Without<Constructing>,
        Without<Repairing>,
        Without<MoveTarget>,
        Without<Path>,
        Without<ActiveOrder>,
        Without<Sheltered>,
        Without<SeekingShelter>,
    ),
>;

fn track_idle_pawns(candidates: IdlePawnQuery, mut idle: ResMut<IdlePawns>) {
    let mut list: Vec<Entity> = candidates
        .iter()
        .filter(|(_, kind, team)| **kind == UnitKind::Pawn && **team == Team::Player)
        .map(|(entity, ..)| entity)
        .collect();
    list.sort_by_key(|entity| entity.index_u32());
    if idle.list != list {
        idle.list = list;
    }
}

fn jump_to_idle_pawn_on_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut idle: ResMut<IdlePawns>,
    selected: Query<Entity, With<Selected>>,
    transforms: Query<&Transform, Without<MainCamera>>,
    camera: Single<&mut Transform, With<MainCamera>>,
) {
    if keys.just_pressed(NEXT_IDLE_KEY) {
        jump_to_next(&mut commands, &mut idle, &selected, &transforms, camera);
    }
}

fn jump_to_next(
    commands: &mut Commands,
    idle: &mut IdlePawns,
    selected: &Query<Entity, With<Selected>>,
    transforms: &Query<&Transform, Without<MainCamera>>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    let Some(pawn) = next_idle(&idle.list, idle.last) else {
        return;
    };
    let Ok(pawn_transform) = transforms.get(pawn) else {
        return;
    };
    idle.last = Some(pawn);
    for entity in selected {
        commands.entity(entity).remove::<Selected>();
    }
    commands.entity(pawn).insert(Selected);
    let target = clamp_to_map(pawn_transform.translation.truncate(), map_half_size());
    camera.translation.x = target.x;
    camera.translation.y = target.y;
}

fn press_idle_badge(
    activate: On<Activate>,
    badges: Query<(), With<IdleBadge>>,
    mut commands: Commands,
    mut idle: ResMut<IdlePawns>,
    selected: Query<Entity, With<Selected>>,
    transforms: Query<&Transform, Without<MainCamera>>,
    camera: Single<&mut Transform, With<MainCamera>>,
) {
    if badges.contains(activate.event().entity) {
        jump_to_next(&mut commands, &mut idle, &selected, &transforms, camera);
    }
}

fn spawn_idle_badge(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    slot: Single<Entity, With<HudBadgeSlot>>,
) {
    commands
        .spawn((
            Name::new("IdleBadge"),
            IdleBadge,
            kit_button(&asset_server, Tone::Red),
            Node {
                display: Display::None,
                height: Val::Px(BADGE_HEIGHT),
                padding: UiRect::new(Val::Px(8.0), Val::Px(12.0), Val::Px(0.0), Val::Px(3.0)),
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            ChildOf(*slot),
        ))
        .with_children(|badge| {
            badge.spawn((
                ImageNode::new(asset_server.load(avatar_path(BADGE_AVATAR))),
                Node {
                    width: Val::Px(BADGE_AVATAR_SIZE),
                    height: Val::Px(BADGE_AVATAR_SIZE),
                    ..default()
                },
            ));
            badge.spawn((IdleBadgeLabel, bold_text("", 16.0)));
        });
}

fn refresh_idle_badge(
    idle: Res<IdlePawns>,
    mut badge: Single<&mut Node, With<IdleBadge>>,
    mut label: Single<&mut Text, With<IdleBadgeLabel>>,
) {
    let count = idle.list.len();
    set_display(&mut badge, count > 0);
    if count > 0 {
        set_text(&mut label, idle_label(count));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    fn entities(count: u32) -> Vec<Entity> {
        (1..=count)
            .map(Entity::from_raw_u32)
            .map(Option::unwrap)
            .collect()
    }

    #[test]
    fn next_idle_starts_at_the_first_and_wraps_around() {
        let idle = entities(3);
        assert_eq!(next_idle(&idle, None), Some(idle[0]));
        assert_eq!(next_idle(&idle, Some(idle[0])), Some(idle[1]));
        assert_eq!(next_idle(&idle, Some(idle[2])), Some(idle[0]));
    }

    #[test]
    fn next_idle_restarts_when_the_last_pick_got_busy() {
        let idle = entities(3);
        let gone = Entity::from_raw_u32(99).unwrap();
        assert_eq!(next_idle(&idle, Some(gone)), Some(idle[0]));
        assert_eq!(next_idle(&[], None), None);
    }

    #[test]
    fn idle_label_uses_singular_and_plural() {
        assert_eq!(idle_label(1), "1 peão parado");
        assert_eq!(idle_label(3), "3 peões parados");
    }

    fn idle_sim() -> Sim {
        let mut sim = Sim::new();
        sim.app
            .init_resource::<IdlePawns>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (track_idle_pawns, jump_to_idle_pawn_on_key).chain());
        sim.world_mut().spawn((MainCamera, Transform::default()));
        sim
    }

    fn press_next(sim: &mut Sim) {
        sim.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(NEXT_IDLE_KEY);
        sim.step();
        let mut keys = sim.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(NEXT_IDLE_KEY);
        keys.clear();
    }

    fn camera_position(sim: &mut Sim) -> Vec2 {
        sim.world_mut()
            .query_filtered::<&Transform, With<MainCamera>>()
            .single(sim.world())
            .unwrap()
            .translation
            .truncate()
    }

    #[test]
    fn counts_only_idle_player_pawns_and_cycles_with_the_key() {
        let mut sim = idle_sim();
        let first = sim.spawn_player(UnitKind::Pawn, IVec2::new(4, 4));
        let second = sim.spawn_player(UnitKind::Pawn, IVec2::new(14, 10));
        let walker = sim.spawn_player(UnitKind::Pawn, IVec2::new(8, 8));
        sim.spawn_player(UnitKind::Warrior, IVec2::new(9, 9));
        sim.spawn_enemy(UnitKind::Pawn, IVec2::new(20, 12));
        sim.move_units(&[walker], crate::core::grid::tile_center(IVec2::new(18, 4)));
        sim.run_secs(0.2);

        assert_eq!(sim.resource::<IdlePawns>().list, vec![first, second]);

        press_next(&mut sim);
        assert!(sim.has::<Selected>(first));
        assert!(!sim.has::<Selected>(second));
        assert_eq!(camera_position(&mut sim), sim.pos(first));

        press_next(&mut sim);
        assert!(sim.has::<Selected>(second));
        assert!(!sim.has::<Selected>(first));
        assert_eq!(camera_position(&mut sim), sim.pos(second));

        press_next(&mut sim);
        assert!(sim.has::<Selected>(first));
    }

    #[test]
    fn pawn_that_finishes_walking_becomes_idle() {
        let mut sim = idle_sim();
        let walker = sim.spawn_player(UnitKind::Pawn, IVec2::new(8, 8));
        sim.move_units(&[walker], crate::core::grid::tile_center(IVec2::new(10, 8)));
        sim.run_secs(0.2);
        assert!(sim.resource::<IdlePawns>().list.is_empty());
        let arrived = sim.run_until(10.0, |sim| {
            sim.resource::<IdlePawns>().list.contains(&walker)
        });
        assert!(arrived);
    }
}
