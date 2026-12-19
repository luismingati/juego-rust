use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::core::balance::Balance;
use crate::meta::relic_card::{RelicCardLook, spawn_relic_card};
use crate::meta::relics::RelicId;
use crate::meta::tribute::{ChooseRelic, Tribute};
use crate::ui::kit::{GOOD_INK, INK, MUTED_INK, centered_text};

pub struct TributeViewPlugin;

impl Plugin for TributeViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_tribute_card)
            .add_systems(Update, fill_tribute_slots);
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct TributeSlot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct TributeCard(RelicId);

pub fn tribute_heading(tribute: &Tribute) -> Option<String> {
    match (tribute.offer.is_empty(), tribute.chosen) {
        (true, _) => None,
        (false, None) => Some("Tributo: escolha uma Relíquia para levar.".to_string()),
        (false, Some(relic)) => Some(format!("{} entrou no seu tesouro.", relic.name())),
    }
}

pub fn card_look(tribute: &Tribute, relic: RelicId) -> RelicCardLook {
    match tribute.chosen {
        None => RelicCardLook::Open,
        Some(chosen) if chosen == relic => RelicCardLook::Chosen,
        Some(_) => RelicCardLook::Faded,
    }
}

fn fill_tribute_slots(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    tribute: Res<Tribute>,
    slots: Query<(Entity, Ref<TributeSlot>)>,
) {
    for (slot, marker) in &slots {
        if !tribute.is_changed() && !marker.is_added() {
            continue;
        }
        commands.entity(slot).despawn_related::<Children>();
        let Some(heading) = tribute_heading(&tribute) else {
            continue;
        };
        let heading_color = if tribute.pending() { INK } else { GOOD_INK };
        commands.entity(slot).with_children(|slot| {
            slot.spawn(centered_text(heading, 20.0, heading_color));
            slot.spawn(Node {
                column_gap: Val::Px(18.0),
                margin: UiRect::top(Val::Px(14.0)),
                ..default()
            })
            .with_children(|row| {
                for relic in &tribute.offer {
                    spawn_relic_card(
                        row,
                        &asset_server,
                        &balance.relics,
                        *relic,
                        card_look(&tribute, *relic),
                        TributeCard(*relic),
                    );
                }
            });
            if tribute.pending() {
                slot.spawn((
                    Node {
                        margin: UiRect::top(Val::Px(8.0)),
                        ..default()
                    },
                    centered_text("A escolha fica salva no Perfil.", 14.0, MUTED_INK),
                ));
            }
        });
    }
}

fn press_tribute_card(
    activate: On<Activate>,
    cards: Query<&TributeCard>,
    mut choose: MessageWriter<ChooseRelic>,
) {
    if let Ok(TributeCard(relic)) = cards.get(activate.event().entity) {
        choose.write(ChooseRelic(*relic));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_asks_for_a_choice_then_confirms_it() {
        let mut tribute = Tribute {
            offer: vec![RelicId::Mill, RelicId::OldVault],
            chosen: None,
        };
        assert!(tribute_heading(&tribute).unwrap().contains("escolha"));
        assert_eq!(card_look(&tribute, RelicId::Mill), RelicCardLook::Open);
        tribute.chosen = Some(RelicId::Mill);
        assert!(tribute_heading(&tribute).unwrap().starts_with("Moinho"));
        assert_eq!(card_look(&tribute, RelicId::Mill), RelicCardLook::Chosen);
        assert_eq!(card_look(&tribute, RelicId::OldVault), RelicCardLook::Faded);
        assert_eq!(tribute_heading(&Tribute::default()), None);
    }
}
