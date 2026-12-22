use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::cards::fusions::FusionHint;
use crate::rounds::decisions::PendingDecision;
use crate::ui::hand_reveal::{
    CardPose, Flourish, back_display, pose_transform, reveal_end, reveal_pose,
};
use crate::ui::hand_view::{CardArt, FUSION_NOTE_COLOR, card_glows, fusion_note, glows_shadow};
use crate::ui::kit::{
    ALERT_INK, CREAM, Icon, MUTED_INK, Skin, Tint, Tone, bold_text, centered_text,
    full_screen_shade, icon, kit_button, set_display, set_text, skin_image,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct ChoiceViewPlugin;

impl Plugin for ChoiceViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingChoice>()
            .init_resource::<ChoiceReveal>()
            .add_message::<ChoiceMade>()
            .add_message::<ChoiceDeclined>()
            .add_observer(press_choice)
            .add_observer(press_decline)
            .add_systems(Startup, spawn_choice_screen)
            .add_systems(
                Update,
                (
                    track_reveal,
                    show_choice_screen,
                    rebuild_choices,
                    animate_reveal,
                )
                    .chain()
                    .in_set(ChoiceScreenSet),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChoiceScreenSet;

#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceOption {
    pub name: String,
    pub text: String,
    pub art: CardArt,
    pub notes: Vec<ChoiceNote>,
    pub hint: Option<FusionHint>,
    pub closed: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceNote {
    pub title: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceOffer {
    pub ribbon: String,
    pub title: String,
    pub badge: String,
    pub hint: String,
    pub options: Vec<ChoiceOption>,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PendingChoice {
    offers: [Option<ChoiceOffer>; PendingDecision::COUNT],
    elsewhere: Option<PendingDecision>,
}

impl PendingChoice {
    pub fn offer(&self, origin: PendingDecision) -> Option<&ChoiceOffer> {
        self.offers[origin as usize].as_ref()
    }

    pub fn set(&mut self, origin: PendingDecision, offer: Option<ChoiceOffer>) {
        self.offers[origin as usize] = offer;
    }

    pub fn shown(&self) -> Option<(PendingDecision, &ChoiceOffer)> {
        PendingDecision::in_order()
            .take_while(|origin| self.elsewhere != Some(*origin))
            .find_map(|origin| self.offer(origin).map(|offer| (origin, offer)))
    }

    pub fn answer_elsewhere(&mut self, decision: Option<PendingDecision>) {
        self.elsewhere = decision;
    }

    pub fn is_answered_elsewhere(&self, decision: PendingDecision) -> bool {
        self.elsewhere == Some(decision)
    }

    pub fn shown_offer(&self) -> Option<&ChoiceOffer> {
        self.shown().map(|(_, offer)| offer)
    }
}

pub fn offer_choice(
    pending: &mut ResMut<PendingChoice>,
    origin: PendingDecision,
    offer: Option<ChoiceOffer>,
) {
    if pending.offer(origin) != offer.as_ref() {
        pending.set(origin, offer);
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceMade {
    pub origin: PendingDecision,
    pub option: usize,
}

impl ChoiceMade {
    pub fn option_of(self, origin: PendingDecision) -> Option<usize> {
        (self.origin == origin).then_some(self.option)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceDeclined(pub PendingDecision);

pub fn decline_label(origin: PendingDecision) -> Option<&'static str> {
    (origin == PendingDecision::Omen).then_some("Recusar")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChoicePlace {
    Middle,
    Corner,
}

impl ChoicePlace {
    fn of(origin: PendingDecision) -> Self {
        match origin {
            PendingDecision::Omen => Self::Corner,
            _ => Self::Middle,
        }
    }

    fn across(self) -> AlignItems {
        match self {
            Self::Middle => AlignItems::Center,
            Self::Corner => AlignItems::FlexEnd,
        }
    }

    fn along(self) -> JustifyContent {
        match self {
            Self::Middle => JustifyContent::Center,
            Self::Corner => JustifyContent::FlexEnd,
        }
    }

    fn backdrop(self) -> Color {
        match self {
            Self::Middle => BACKDROP,
            Self::Corner => Color::NONE,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ChoiceReveal {
    shown: Option<ChoiceOffer>,
    opened_at: Option<f32>,
}

impl ChoiceReveal {
    pub fn settled(offer: &ChoiceOffer) -> Self {
        Self {
            shown: Some(offer.clone()),
            opened_at: None,
        }
    }

    pub fn observe(&mut self, offer: Option<&ChoiceOffer>, now: f32) {
        if offer.is_some() && offer != self.shown.as_ref() {
            self.opened_at = Some(now);
        }
        self.shown = offer.cloned();
    }

    fn flourishes(&self) -> Vec<Flourish> {
        let count = self.shown.as_ref().map_or(0, |offer| offer.options.len());
        vec![Flourish::Plain; count]
    }

    pub fn pose(&self, index: usize, now: f32) -> CardPose {
        let flourishes = self.flourishes();
        match self.opened_at {
            Some(opened_at) if index < flourishes.len() => {
                reveal_pose(&flourishes, index, now - opened_at)
            }
            _ => CardPose::SETTLED,
        }
    }

    pub fn animating(&self, now: f32) -> bool {
        self.opened_at
            .is_some_and(|opened_at| now - opened_at <= reveal_end(&self.flourishes()))
    }
}

#[derive(Component)]
struct ChoiceScreen;

#[derive(Component)]
struct ChoiceRow;

#[derive(Component)]
struct ChoiceRibbon;

#[derive(Component)]
struct ChoiceTitle;

#[derive(Component)]
struct ChoiceHint;

#[derive(Component)]
struct DeclineButton;

#[derive(Component)]
struct DeclineLabel;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct ChoiceButton(usize);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct ChoiceBack(usize);

const RIBBON_SIZE: Vec2 = Vec2::new(420.0, 72.0);
const CHOICE_SIZE: Vec2 = Vec2::new(230.0, 250.0);
const DECLINE_SIZE: Vec2 = Vec2::new(150.0, 44.0);
const CORNER_MARGIN: f32 = 10.0;
const ART_HEIGHT: f32 = 80.0;
const CLOSED_TINT: Color = Color::srgb(0.42, 0.4, 0.4);
const CLOSED_INK: Color = Color::srgb(1.0, 0.62, 0.5);
const NOTE_COLOR: Color = Color::srgb(1.0, 0.82, 0.35);
const BADGE_RISE: f32 = 14.0;
const BACK_CREST_SIZE: f32 = 64.0;
const BACKDROP: Color = Color::srgba(0.04, 0.05, 0.07, 0.55);

fn spawn_choice_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("ChoiceScreen"),
            ChoiceScreen,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                padding: UiRect::all(Val::Px(CORNER_MARGIN)),
                ..full_screen_shade()
            },
            BackgroundColor(BACKDROP),
            GlobalZIndex(7),
        ))
        .with_children(|screen| {
            screen
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|column| spawn_choice_panel(column, &asset_server));
        });
}

fn spawn_choice_panel(column: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    column
        .spawn((
            Node {
                width: Val::Px(RIBBON_SIZE.x),
                height: Val::Px(RIBBON_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(10.0)),
                margin: UiRect::bottom(Val::Px(-12.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(Tint::Blue)),
            GlobalZIndex(8),
        ))
        .with_child((ChoiceRibbon, bold_text("", 30.0)));
    column
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                padding: UiRect::new(Val::Px(20.0), Val::Px(20.0), Val::Px(34.0), Val::Px(30.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Paper),
        ))
        .with_children(|panel| {
            panel.spawn((ChoiceTitle, centered_text("", 18.0, MUTED_INK)));
            panel.spawn((
                ChoiceRow,
                Node {
                    column_gap: Val::Px(20.0),
                    ..default()
                },
            ));
            spawn_decline_button(panel, asset_server);
            panel.spawn((ChoiceHint, centered_text("", 15.0, ALERT_INK)));
        });
}

fn spawn_decline_button(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    panel
        .spawn((
            DeclineButton,
            kit_button(asset_server, Tone::Red),
            Node {
                display: Display::None,
                width: Val::Px(DECLINE_SIZE.x),
                height: Val::Px(DECLINE_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(5.0)),
                ..default()
            },
        ))
        .with_child((DeclineLabel, bold_text("", 16.0)));
}

fn track_reveal(
    pending: Res<PendingChoice>,
    time: Res<Time<Real>>,
    mut reveal: ResMut<ChoiceReveal>,
) {
    if pending.is_changed() {
        reveal.observe(pending.shown_offer(), time.elapsed_secs());
    }
}

fn show_choice_screen(
    pending: Res<PendingChoice>,
    screen: Single<(&mut Node, &mut BackgroundColor), With<ChoiceScreen>>,
    mut decline: Single<&mut Node, (With<DeclineButton>, Without<ChoiceScreen>)>,
    mut label: Single<&mut Text, With<DeclineLabel>>,
) {
    if !pending.is_changed() {
        return;
    }
    let shown = pending.shown().map(|(origin, _)| origin);
    let (mut node, mut backdrop) = screen.into_inner();
    set_display(&mut node, shown.is_some());
    let Some(origin) = shown else {
        return;
    };
    let place = ChoicePlace::of(origin);
    node.justify_content = place.along();
    node.align_items = place.across();
    backdrop.set_if_neq(BackgroundColor(place.backdrop()));
    let refusal = decline_label(origin);
    set_display(&mut decline, refusal.is_some());
    set_text(&mut label, refusal.unwrap_or_default());
}

#[allow(clippy::type_complexity)]
fn rebuild_choices(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pending: Res<PendingChoice>,
    reveal: Res<ChoiceReveal>,
    time: Res<Time<Real>>,
    row: Single<Entity, With<ChoiceRow>>,
    mut texts: ParamSet<(
        Single<&mut Text, With<ChoiceRibbon>>,
        Single<&mut Text, With<ChoiceTitle>>,
        Single<&mut Text, With<ChoiceHint>>,
    )>,
) {
    if !pending.is_changed() {
        return;
    }
    let row = *row;
    commands.entity(row).despawn_children();
    let Some(offer) = pending.shown_offer() else {
        return;
    };
    set_text(&mut texts.p0(), offer.ribbon.clone());
    set_text(&mut texts.p1(), offer.title.clone());
    set_text(&mut texts.p2(), offer.hint.clone());
    let now = time.elapsed_secs();
    let server = asset_server.clone();
    commands.entity(row).with_children(|parent| {
        for (index, option) in offer.options.iter().enumerate() {
            let pose = reveal.pose(index, now);
            spawn_choice(parent, &server, index, option, &offer.badge, pose, now);
        }
    });
}

fn spawn_choice(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    index: usize,
    option: &ChoiceOption,
    badge: &str,
    pose: CardPose,
    now: f32,
) {
    let mut paper = skin_image(asset_server, Skin::SpecialPaper);
    if option.closed.is_some() {
        paper.color = CLOSED_TINT;
    }
    parent
        .spawn((
            Button,
            Hovered::default(),
            ChoiceButton(index),
            Node {
                width: Val::Px(CHOICE_SIZE.x),
                min_height: Val::Px(CHOICE_SIZE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(0.0), Val::Px(18.0)),
                ..default()
            },
            pose_transform(pose, now),
            paper,
            glows_shadow(card_glows(None, option.hint == Some(FusionHint::Glow), 1.0)),
        ))
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Px(CHOICE_SIZE.x - 6.0),
                    height: Val::Px(40.0),
                    margin: UiRect::top(Val::Px(-BADGE_RISE)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(7.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                skin_image(asset_server, Skin::Ribbon(Tint::Yellow)),
            ))
            .with_child(bold_text(badge.to_string(), 14.0));
            let mut art = ImageNode::new(asset_server.load(option.art.path));
            art.rect = option
                .art
                .frame
                .map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
            body.spawn((
                art,
                Node {
                    height: Val::Px(ART_HEIGHT),
                    max_width: Val::Px(CHOICE_SIZE.x - 50.0),
                    ..default()
                },
            ));
            body.spawn(centered_text(option.name.clone(), 20.0, CREAM));
            body.spawn(centered_text(option.text.clone(), 14.0, CREAM));
            if let Some(reason) = option.closed {
                body.spawn(centered_text(reason, 14.0, CLOSED_INK));
            }
            for note in &option.notes {
                spawn_note(body, note);
            }
            if let Some(note) = fusion_note(option.hint) {
                body.spawn(centered_text(note, 13.0, FUSION_NOTE_COLOR));
            }
            spawn_choice_back(body, asset_server, index, pose);
        });
}

fn spawn_note(body: &mut ChildSpawnerCommands, note: &ChoiceNote) {
    body.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|column| {
        column.spawn(centered_text(note.title.clone(), 13.0, NOTE_COLOR));
        column.spawn(centered_text(note.text.clone(), 12.0, CREAM));
    });
}

fn spawn_choice_back(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    index: usize,
    pose: CardPose,
) {
    parent
        .spawn((
            ChoiceBack(index),
            Node {
                display: back_display(pose),
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(-BADGE_RISE),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image(asset_server, Skin::Wood),
            Pickable::IGNORE,
        ))
        .with_child((
            icon(asset_server, Icon::Shield, BACK_CREST_SIZE),
            Pickable::IGNORE,
        ));
}

fn animate_reveal(
    reveal: Res<ChoiceReveal>,
    time: Res<Time<Real>>,
    mut settling: Local<bool>,
    mut choices: Query<(&ChoiceButton, &mut UiTransform)>,
    mut backs: Query<(&ChoiceBack, &mut Node)>,
) {
    let now = time.elapsed_secs();
    let animating = reveal.animating(now);
    if !animating && !*settling {
        return;
    }
    *settling = animating;
    for (choice, mut transform) in &mut choices {
        transform.set_if_neq(pose_transform(reveal.pose(choice.0, now), now));
    }
    for (back, mut node) in &mut backs {
        let display = back_display(reveal.pose(back.0, now));
        if node.display != display {
            node.display = display;
        }
    }
}

fn press_choice(
    activate: On<Activate>,
    buttons: Query<&ChoiceButton>,
    pending: Res<PendingChoice>,
    reveal: Res<ChoiceReveal>,
    time: Res<Time<Real>>,
    mut choices: MessageWriter<ChoiceMade>,
) {
    let Ok(&ChoiceButton(option)) = buttons.get(activate.event().entity) else {
        return;
    };
    let Some((origin, offer)) = pending.shown() else {
        return;
    };
    if offer
        .options
        .get(option)
        .is_some_and(|o| o.closed.is_some())
    {
        return;
    }
    if reveal.pose(option, time.elapsed_secs()).face_up() {
        choices.write(ChoiceMade { origin, option });
    }
}

fn press_decline(
    activate: On<Activate>,
    buttons: Query<(), With<DeclineButton>>,
    pending: Res<PendingChoice>,
    mut declined: MessageWriter<ChoiceDeclined>,
) {
    if !buttons.contains(activate.event().entity) {
        return;
    }
    if let Some((origin, _)) = pending.shown() {
        declined.write(ChoiceDeclined(origin));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::hand_reveal::{CardSide, FIRST_FLIP_AT, FLIP_SECS, FLIP_STAGGER};

    fn offer(names: &[&str]) -> ChoiceOffer {
        ChoiceOffer {
            ribbon: "Escolha".into(),
            title: "Escolha uma".into(),
            badge: "Nível 2".into(),
            hint: "Escolha antes de batalhar".into(),
            options: names
                .iter()
                .map(|name| ChoiceOption {
                    closed: None,
                    hint: None,
                    name: (*name).into(),
                    text: format!("{name} faz algo"),
                    art: CardArt::image("tiny_swords/arte.png"),
                    notes: Vec::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn a_decision_with_its_own_screen_holds_only_the_later_ones() {
        let specialization = offer(&["A", "B", "C"]);
        let decree = offer(&["D", "E", "F"]);
        let mut pending = PendingChoice::default();
        pending.set(PendingDecision::Specialization, Some(specialization));
        pending.answer_elsewhere(Some(PendingDecision::Ark));
        assert_eq!(pending.shown(), None);
        pending.set(PendingDecision::Decree, Some(decree.clone()));
        assert_eq!(pending.shown(), Some((PendingDecision::Decree, &decree)));
        pending.set(PendingDecision::Decree, None);
        pending.answer_elsewhere(None);
        assert!(pending.shown().is_some());
    }

    #[test]
    fn each_origin_only_replaces_its_own_offer() {
        let decree = offer(&["A", "B", "C"]);
        let specialization = offer(&["D", "E", "F"]);
        let mut pending = PendingChoice::default();
        pending.set(PendingDecision::Decree, Some(decree.clone()));
        pending.set(
            PendingDecision::Specialization,
            Some(specialization.clone()),
        );
        pending.set(PendingDecision::Refinement, None);
        assert_eq!(pending.shown(), Some((PendingDecision::Decree, &decree)));
        pending.set(PendingDecision::Specialization, None);
        assert_eq!(pending.shown(), Some((PendingDecision::Decree, &decree)));
        pending.set(
            PendingDecision::Specialization,
            Some(specialization.clone()),
        );
        pending.set(PendingDecision::Decree, None);
        assert_eq!(
            pending.shown(),
            Some((PendingDecision::Specialization, &specialization))
        );
        pending.set(PendingDecision::Specialization, None);
        assert_eq!(pending.shown(), None);
    }

    #[test]
    fn the_trait_comes_first_then_decree_refinement_specialization_and_doctrine() {
        let mut pending = PendingChoice::default();
        for origin in [
            PendingDecision::Doctrine,
            PendingDecision::Specialization,
            PendingDecision::Refinement,
            PendingDecision::Decree,
            PendingDecision::Trait,
        ] {
            pending.set(origin, Some(offer(&["A", "B"])));
            assert_eq!(pending.shown().map(|(shown, _)| shown), Some(origin));
        }
    }

    #[test]
    fn only_the_omen_can_be_declined() {
        let declinable: Vec<PendingDecision> = PendingDecision::in_order()
            .filter(|origin| decline_label(*origin).is_some())
            .collect();
        assert_eq!(declinable, [PendingDecision::Omen]);
    }

    #[test]
    fn an_answer_is_only_read_by_the_origin_that_was_on_screen() {
        let made = ChoiceMade {
            origin: PendingDecision::Decree,
            option: 2,
        };
        assert_eq!(made.option_of(PendingDecision::Decree), Some(2));
        assert_eq!(made.option_of(PendingDecision::Refinement), None);
        assert_eq!(made.option_of(PendingDecision::Specialization), None);
    }

    #[test]
    fn options_turn_face_up_one_at_a_time_after_the_screen_opens() {
        let three = offer(&["A", "B", "C"]);
        let mut reveal = ChoiceReveal::default();
        reveal.observe(Some(&three), 5.0);
        assert_eq!(reveal.pose(0, 5.0).side, CardSide::Back);
        let first_up = 5.0 + FIRST_FLIP_AT + FLIP_SECS + 0.01;
        assert!(reveal.pose(0, first_up).face_up());
        assert!(!reveal.pose(1, first_up).face_up());
        let last_up = first_up + 2.0 * FLIP_STAGGER;
        assert!(reveal.pose(2, last_up).face_up());
        assert!(!reveal.animating(last_up));
    }

    #[test]
    fn the_reveal_matches_the_hand_reveal_pose() {
        let two = offer(&["A", "B"]);
        let mut reveal = ChoiceReveal::default();
        reveal.observe(Some(&two), 1.0);
        assert_eq!(
            reveal.pose(1, 1.75),
            reveal_pose(&[Flourish::Plain; 2], 1, 0.75)
        );
    }

    #[test]
    fn seeing_the_same_offer_again_keeps_the_reveal_going() {
        let two = offer(&["A", "B"]);
        let mut reveal = ChoiceReveal::default();
        reveal.observe(Some(&two), 1.0);
        reveal.observe(Some(&two), 1.4);
        assert_eq!(
            reveal.pose(1, 1.5),
            reveal_pose(&[Flourish::Plain; 2], 1, 0.5)
        );
    }

    #[test]
    fn a_different_offer_starts_a_new_reveal() {
        let mut reveal = ChoiceReveal::default();
        reveal.observe(Some(&offer(&["A", "B"])), 1.0);
        reveal.observe(None, 3.0);
        reveal.observe(Some(&offer(&["C", "D"])), 8.0);
        assert_eq!(reveal.pose(0, 8.0).side, CardSide::Back);
    }

    #[test]
    fn a_settled_offer_shows_every_option_face_up() {
        let two = offer(&["A", "B"]);
        let mut reveal = ChoiceReveal::settled(&two);
        reveal.observe(Some(&two), 2.0);
        assert_eq!(reveal.pose(0, 2.0), CardPose::SETTLED);
        assert_eq!(reveal.pose(1, 2.0), CardPose::SETTLED);
    }
}
