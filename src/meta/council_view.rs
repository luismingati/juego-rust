use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::meta::council::BeginRun;
use crate::meta::profile::{Profile, record_label};
use crate::rounds::RunPhase;
use crate::ui::kit::{
    CREAM, INK, Icon, MUTED_CREAM, MUTED_INK, Skin, Tint, Tone, bold_text, centered_text,
    full_screen_shade, hint_plate, icon, kit_button, shadowed_text, skin_image, text,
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
        .add_observer(press_council_button);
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
}

impl CouncilSection {
    pub const ALL: [Self; 3] = [Self::House, Self::Crest, Self::Relics];

    pub fn title(self) -> &'static str {
        match self {
            Self::House => "Casa",
            Self::Crest => "Brasão",
            Self::Relics => "Relíquias",
        }
    }

    fn tint(self) -> Tint {
        match self {
            Self::House => Tint::Yellow,
            Self::Crest => Tint::Red,
            Self::Relics => Tint::Purple,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum CouncilButton {
    Begin,
    Quit,
}

const BACKDROP: Color = Color::srgb(0.13, 0.1, 0.08);
const TITLE_SIZE: Vec2 = Vec2::new(520.0, 84.0);
const SECTION_SIZE: Vec2 = Vec2::new(300.0, 330.0);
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
            spawn_title(screen, &asset_server);
            screen
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(18.0),
                    padding: UiRect::top(Val::Px(14.0)),
                    ..default()
                })
                .with_children(|panel| {
                    panel.spawn(shadowed_text(
                        "Prepare o reino antes da próxima defesa.",
                        20.0,
                        MUTED_CREAM,
                    ));
                    spawn_profile_strip(panel, &asset_server, &profile);
                    spawn_sections(panel, &asset_server);
                    spawn_buttons(panel, &asset_server);
                });
        });
}

fn spawn_title(screen: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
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
        .with_child(bold_text("Conselho", 40.0));
}

fn spawn_profile_strip(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    profile: &Profile,
) {
    panel
        .spawn(Node {
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|strip| {
            for (label, value) in profile_lines(profile) {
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

fn spawn_sections(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    panel
        .spawn(Node {
            column_gap: Val::Px(18.0),
            margin: UiRect::top(Val::Px(8.0)),
            ..default()
        })
        .with_children(|row| {
            for section in CouncilSection::ALL {
                spawn_section(row, asset_server, section);
            }
        });
}

fn spawn_section(
    row: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    section: CouncilSection,
) {
    row.spawn((
        Node {
            width: Val::Px(SECTION_SIZE.x),
            height: Val::Px(SECTION_SIZE.y),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(0.0), Val::Px(24.0)),
            ..default()
        },
        skin_image(asset_server, Skin::Paper),
    ))
    .with_children(|column| {
        column
            .spawn((
                Node {
                    width: Val::Px(SECTION_SIZE.x - 30.0),
                    height: Val::Px(SECTION_RIBBON_HEIGHT),
                    margin: UiRect::top(Val::Px(-16.0)),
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
            column_gap: Val::Px(24.0),
            margin: UiRect::top(Val::Px(10.0)),
            ..default()
        })
        .with_children(|buttons| {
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
    fn every_section_has_its_own_title() {
        let titles: Vec<&str> = CouncilSection::ALL.iter().map(|s| s.title()).collect();
        assert_eq!(titles, ["Casa", "Brasão", "Relíquias"]);
    }
}
