use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::meta::council::{BeginRun, ChooseCouncilTab, CouncilTab};
use crate::meta::profile::{Profile, record_label};
use crate::meta::run_summary::spawn_run_summary;
use crate::rounds::RunPhase;
use crate::ui::kit::{
    CREAM, INK, Icon, MUTED_INK, Skin, Tint, Tone, bold_text, centered_text, full_screen_shade,
    hint_plate, icon, kit_button, set_display, shadowed_text, skin_image, skin_image_scaled, text,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct CouncilViewPlugin;

impl Plugin for CouncilViewPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            OnEnter(RunPhase::Council),
            (CouncilViewSet::Frame, CouncilViewSet::Sections).chain(),
        )
        .add_systems(
            OnEnter(RunPhase::Council),
            spawn_council.in_set(CouncilViewSet::Frame),
        )
        .add_systems(
            Update,
            (show_chosen_tab, paint_tabs).run_if(in_state(RunPhase::Council)),
        )
        .add_observer(press_council_button)
        .add_observer(press_tab);
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CouncilViewSet {
    Frame,
    Sections,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CouncilSection {
    House,
    Crest,
    Relics,
    Trials,
    Omens,
}

impl CouncilSection {
    pub fn title(self) -> &'static str {
        match self {
            Self::House => "Casa",
            Self::Crest => "Brasão",
            Self::Relics => "Relíquias",
            Self::Trials => "Provações",
            Self::Omens => "Presságios",
        }
    }

    fn tint(self) -> Tint {
        match self {
            Self::House => Tint::Yellow,
            Self::Crest => Tint::Red,
            Self::Relics => Tint::Purple,
            Self::Trials => Tint::Black,
            Self::Omens => Tint::Blue,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChroniclesSection {
    Feats,
    Codex,
}

impl ChroniclesSection {
    pub const ALL: [Self; 2] = [Self::Feats, Self::Codex];
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct CouncilPage(CouncilTab);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct TabButton(CouncilTab);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct TabLabel(CouncilTab);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TabLook {
    Chosen,
    Hovered,
    Idle,
}

fn tab_look(tab: CouncilTab, chosen: CouncilTab, hovered: bool) -> TabLook {
    match (tab == chosen, hovered) {
        (true, _) => TabLook::Chosen,
        (false, true) => TabLook::Hovered,
        (false, false) => TabLook::Idle,
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum CouncilButton {
    Begin,
    Quit,
}

const BACKDROP: Color = Color::srgb(0.13, 0.1, 0.08);
const TAB_CORNER_SCALE: f32 = 0.18;
const TITLE_SIZE: Vec2 = Vec2::new(520.0, 84.0);
const CREST_SECTION: Vec2 = Vec2::new(480.0, 190.0);
const RELICS_SECTION: Vec2 = Vec2::new(744.0, 190.0);
const TRIALS_SECTION: Vec2 = Vec2::new(530.0, 462.0);
const OMENS_SECTION: Vec2 = Vec2::new(694.0, 462.0);
const SECTION_RIBBON_WIDTH: f32 = 270.0;
const SECTION_RIBBON_OVERHANG: f32 = 16.0;
const HONOR_TOP: f32 = 60.0;
const HONOR_INK: Color = Color::srgb(1.0, 0.88, 0.48);
const TAB_SIZE: Vec2 = Vec2::new(190.0, 40.0);
pub const PAGE_HEIGHT: f32 = 484.0;
const PAGE_GAP: f32 = 10.0;
const IDLE_TAB: Color = Color::srgb(0.62, 0.59, 0.54);
const IDLE_TAB_INK: Color = Color::srgb(0.16, 0.11, 0.07);
const HOVERED_TAB: Color = Color::srgb(0.82, 0.79, 0.74);
const SECTION_RIBBON_HEIGHT: f32 = 46.0;
const STAT_INK: Color = Color::srgb(0.45, 0.22, 0.08);
pub const SECTION_ART_SIZE: f32 = 88.0;

pub fn profile_lines(profile: &Profile) -> [(&'static str, String); 3] {
    [
        ("Runs jogadas", profile.runs_played.to_string()),
        ("Vitórias", profile.victories.to_string()),
        ("Recorde", record_label(profile.best_round)),
    ]
}

pub fn section_body(
    sections: &Query<(Entity, &CouncilSection)>,
    wanted: CouncilSection,
) -> Option<Entity> {
    sections
        .iter()
        .find(|(_, section)| **section == wanted)
        .map(|(entity, _)| entity)
}

pub fn chronicles_body(
    sections: &Query<(Entity, &ChroniclesSection)>,
    wanted: ChroniclesSection,
) -> Option<Entity> {
    sections
        .iter()
        .find(|(_, section)| **section == wanted)
        .map(|(entity, _)| entity)
}

pub fn spawn_section_summary(
    body: &mut ChildSpawnerCommands,
    art: impl Bundle,
    name: &str,
    detail: &str,
    hint: &str,
) {
    body.spawn(art);
    body.spawn(centered_text(name, 22.0, INK));
    body.spawn(centered_text(detail, 16.0, STAT_INK));
    body.spawn((
        Node {
            margin: UiRect::top(Val::Px(6.0)),
            ..default()
        },
        centered_text(hint, 14.0, MUTED_INK),
    ));
}

fn spawn_council(mut commands: Commands, asset_server: Res<AssetServer>, profile: Res<Profile>) {
    commands
        .spawn((
            Name::new("Council"),
            DespawnOnExit(RunPhase::Council),
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::Flex,
                ..full_screen_shade()
            },
            BackgroundColor(BACKDROP),
            GlobalZIndex(30),
        ))
        .with_children(|screen| {
            spawn_title(screen, &asset_server, profile.trial_marks.title());
            screen
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(PAGE_GAP),
                    padding: UiRect::top(Val::Px(10.0)),
                    ..default()
                })
                .with_children(|panel| {
                    spawn_tabs(panel, &asset_server);
                    spawn_realm_page(panel, &asset_server, &profile);
                    spawn_trials_page(panel, &asset_server);
                    spawn_chronicles_page(panel);
                    spawn_buttons(panel, &asset_server);
                });
        });
}

fn spawn_tabs(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    panel
        .spawn(Node {
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|tabs| {
            for tab in CouncilTab::ALL {
                tabs.spawn((
                    Name::new(tab.title()),
                    TabButton(tab),
                    Button,
                    Hovered::default(),
                    Node {
                        width: Val::Px(TAB_SIZE.x),
                        height: Val::Px(TAB_SIZE.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(3.0)),
                        ..default()
                    },
                    skin_image_scaled(asset_server, Skin::Paper, TAB_CORNER_SCALE),
                ))
                .with_child((TabLabel(tab), text(tab.title(), 19.0, INK)));
            }
        });
}

fn page_node(tab: CouncilTab) -> impl Bundle {
    (
        Name::new(tab.title()),
        CouncilPage(tab),
        Node {
            height: Val::Px(PAGE_HEIGHT),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(PAGE_GAP),
            ..default()
        },
    )
}

fn spawn_realm_page(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    profile: &Profile,
) {
    panel
        .spawn(page_node(CouncilTab::Realm))
        .with_children(|page| {
            spawn_plate_strip(page, asset_server, profile_lines(profile));
            page.spawn((
                Name::new(CouncilSection::House.title()),
                CouncilSection::House,
                Node::default(),
            ));
            page.spawn(Node {
                column_gap: Val::Px(PAGE_GAP),
                margin: UiRect::top(Val::Px(SECTION_RIBBON_OVERHANG)),
                ..default()
            })
            .with_children(|row| {
                spawn_section(row, asset_server, CouncilSection::Crest, CREST_SECTION);
                spawn_section(row, asset_server, CouncilSection::Relics, RELICS_SECTION);
            });
        });
}

fn spawn_trials_page(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    panel
        .spawn(page_node(CouncilTab::Trials))
        .with_children(|page| {
            page.spawn(Node {
                column_gap: Val::Px(PAGE_GAP),
                margin: UiRect::top(Val::Px(SECTION_RIBBON_OVERHANG)),
                ..default()
            })
            .with_children(|row| {
                spawn_section(row, asset_server, CouncilSection::Trials, TRIALS_SECTION);
                spawn_section(row, asset_server, CouncilSection::Omens, OMENS_SECTION);
            });
        });
}

fn spawn_chronicles_page(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn(page_node(CouncilTab::Chronicles))
        .with_children(|page| {
            for section in ChroniclesSection::ALL {
                page.spawn((
                    section,
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                ));
            }
        });
}

fn show_chosen_tab(tab: Res<CouncilTab>, mut pages: Query<(&CouncilPage, &mut Node)>) {
    for (page, mut node) in &mut pages {
        set_display(&mut node, page.0 == *tab);
    }
}

fn paint_tabs(
    tab: Res<CouncilTab>,
    mut buttons: Query<(&TabButton, &Hovered, &mut ImageNode)>,
    mut labels: Query<(&TabLabel, &mut TextColor)>,
) {
    for (button, hovered, mut image) in &mut buttons {
        let wanted = match tab_look(button.0, *tab, hovered.get()) {
            TabLook::Chosen => Color::WHITE,
            TabLook::Hovered => HOVERED_TAB,
            TabLook::Idle => IDLE_TAB,
        };
        if image.color != wanted {
            image.color = wanted;
        }
    }
    for (label, mut color) in &mut labels {
        let wanted = if label.0 == *tab { INK } else { IDLE_TAB_INK };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

fn press_tab(
    activate: On<Activate>,
    buttons: Query<&TabButton>,
    mut choose: MessageWriter<ChooseCouncilTab>,
) {
    if let Ok(button) = buttons.get(activate.event().entity) {
        choose.write(ChooseCouncilTab(button.0));
    }
}

fn spawn_title(
    screen: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    honor: Option<&'static str>,
) {
    screen
        .spawn((
            Node {
                width: Val::Px(TITLE_SIZE.x),
                height: Val::Px(TITLE_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(12.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(Tint::Blue)),
            GlobalZIndex(31),
        ))
        .with_children(|ribbon| {
            ribbon.spawn(bold_text("Conselho", 40.0));
            if let Some(honor) = honor {
                ribbon
                    .spawn(Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(HONOR_TOP),
                        ..default()
                    })
                    .with_child(shadowed_text(honor, 18.0, HONOR_INK));
            }
        });
}

pub fn spawn_plate_strip(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    lines: impl IntoIterator<Item = (&'static str, String)>,
) {
    panel
        .spawn(Node {
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|strip| {
            for (label, value) in lines {
                strip
                    .spawn(hint_plate(asset_server))
                    .with_children(|plate| {
                        plate
                            .spawn(Node {
                                column_gap: Val::Px(10.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(text(label, 17.0, MUTED_INK));
                                row.spawn(text(value, 20.0, STAT_INK));
                            });
                    });
            }
        });
}

fn spawn_section(
    row: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    section: CouncilSection,
    size: Vec2,
) {
    row.spawn((
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(0.0), Val::Px(20.0)),
            ..default()
        },
        skin_image(asset_server, Skin::Paper),
    ))
    .with_children(|column| {
        column
            .spawn((
                Node {
                    width: Val::Px(SECTION_RIBBON_WIDTH),
                    height: Val::Px(SECTION_RIBBON_HEIGHT),
                    margin: UiRect::top(Val::Px(-SECTION_RIBBON_OVERHANG)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(8.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                skin_image(asset_server, Skin::Ribbon(section.tint())),
            ))
            .with_child(bold_text(section.title(), 20.0));
        column.spawn((
            Name::new(section.title()),
            section,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(8.0),
                flex_grow: 1.0,
                width: Val::Percent(100.0),
                ..default()
            },
        ));
    });
}

fn spawn_buttons(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    panel
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(18.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|buttons| {
            spawn_run_summary(buttons, asset_server);
            spawn_button(
                buttons,
                asset_server,
                CouncilButton::Begin,
                Tone::Blue,
                "Começar",
            );
            spawn_button(
                buttons,
                asset_server,
                CouncilButton::Quit,
                Tone::Red,
                "Sair",
            );
        });
}

fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    action: CouncilButton,
    tone: Tone,
    label: &str,
) {
    parent
        .spawn((
            kit_button(asset_server, tone),
            action,
            Node {
                min_width: Val::Px(210.0),
                height: Val::Px(64.0),
                padding: UiRect::new(Val::Px(28.0), Val::Px(28.0), Val::Px(0.0), Val::Px(8.0)),
                column_gap: Val::Px(10.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|button| {
            if action == CouncilButton::Begin {
                button.spawn(icon(asset_server, Icon::Play, 26.0));
            }
            button.spawn(text(label, 22.0, CREAM));
        });
}

fn press_council_button(
    activate: On<Activate>,
    buttons: Query<&CouncilButton>,
    mut begin: MessageWriter<BeginRun>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    match button {
        CouncilButton::Begin => {
            begin.write(BeginRun);
        }
        CouncilButton::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_lines_show_the_milestone_counters() {
        let profile = Profile {
            runs_played: 12,
            victories: 3,
            best_round: 15,
            ..Profile::default()
        };
        assert_eq!(
            profile_lines(&profile),
            [
                ("Runs jogadas", "12".to_string()),
                ("Vitórias", "3".to_string()),
                ("Recorde", "Dia 15".to_string()),
            ]
        );
    }

    #[test]
    fn only_the_chosen_tab_looks_chosen_even_under_the_cursor() {
        let chosen = CouncilTab::Chronicles;
        assert_eq!(
            tab_look(CouncilTab::Chronicles, chosen, false),
            TabLook::Chosen
        );
        assert_eq!(
            tab_look(CouncilTab::Chronicles, chosen, true),
            TabLook::Chosen
        );
        assert_eq!(tab_look(CouncilTab::Realm, chosen, true), TabLook::Hovered);
        assert_eq!(tab_look(CouncilTab::Realm, chosen, false), TabLook::Idle);
    }
}
