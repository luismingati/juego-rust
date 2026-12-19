use bevy::prelude::*;

use crate::buildings::Population;
use crate::economy::{ResourceKind, Stockpile};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_resource_bar)
            .add_systems(Update, update_resource_bar);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum HudField {
    Stock(ResourceKind),
    Population,
}

const BAR_COLOR: Color = Color::srgba(0.12, 0.09, 0.07, 0.82);
const TEXT_COLOR: Color = Color::srgb(0.98, 0.94, 0.84);
const FONT_SIZE: f32 = 22.0;
const ICON_SIZE: f32 = 34.0;

const FIELDS: [(HudField, &str); 4] = [
    (
        HudField::Stock(ResourceKind::Wood),
        "tiny_swords/UI Elements/UI Elements/Icons/Icon_02.png",
    ),
    (
        HudField::Stock(ResourceKind::Gold),
        "tiny_swords/UI Elements/UI Elements/Icons/Icon_03.png",
    ),
    (
        HudField::Stock(ResourceKind::Meat),
        "tiny_swords/UI Elements/UI Elements/Icons/Icon_04.png",
    ),
    (
        HudField::Population,
        "tiny_swords/UI Elements/UI Elements/Icons/Icon_06.png",
    ),
];

pub fn population_label(population: Population) -> String {
    format!("{}/{}", population.used, population.limit)
}

fn spawn_resource_bar(mut commands: Commands, asset_server: Res<AssetServer>) {
    let bar = commands
        .spawn((
            Name::new("ResourceBar"),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-260.0)),
                width: Val::Px(520.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(BAR_COLOR),
        ))
        .id();
    for (field, icon) in FIELDS {
        let item = commands
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|item| {
                item.spawn((
                    ImageNode::new(asset_server.load(icon)),
                    Node {
                        width: Val::Px(ICON_SIZE),
                        height: Val::Px(ICON_SIZE),
                        ..default()
                    },
                ));
                item.spawn((
                    field,
                    Text::new("0"),
                    TextFont::from_font_size(FONT_SIZE),
                    TextColor(TEXT_COLOR),
                ));
            })
            .id();
        commands.entity(bar).add_child(item);
    }
}

fn update_resource_bar(
    stockpile: Res<Stockpile>,
    population: Res<Population>,
    mut labels: Query<(&HudField, &mut Text)>,
) {
    for (field, mut text) in &mut labels {
        let wanted = match field {
            HudField::Stock(kind) => stockpile.get(*kind).to_string(),
            HudField::Population => population_label(*population),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::balance::Balance;
    use crate::buildings::{BuildingKind, tally_population};

    #[test]
    fn population_label_shows_current_over_limit() {
        assert_eq!(population_label(Population { used: 5, limit: 10 }), "5/10");
    }

    #[test]
    fn population_label_includes_house_bonus_and_queued_units() {
        let balance = Balance {
            base_population: 10,
            house_population_bonus: 5,
            ..Balance::default()
        };
        let structures = [
            (BuildingKind::Castle, 1),
            (BuildingKind::House, 0),
            (BuildingKind::House, 0),
        ];
        let population = tally_population(&balance, &Default::default(), 5, structures);
        assert_eq!(population_label(population), "6/20");
    }
}
