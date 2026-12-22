use bevy::prelude::*;

use crate::board::{Board, Construction, ConstructionKind, Lot, lot_center};
use crate::cards::CardId;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::rounds::audience::offers::{Drawn, PactOffer};
use crate::rounds::audience::scene::AudienceTable;
use crate::rounds::audience::seer::{Promise, SeerMarks};
use crate::rounds::audience::visitors::Pact;
use crate::rounds::audience::{Audience, Visit};
use crate::rounds::run_effects::{RunEffect, RunEffects, Term};
use crate::rounds::traits::{PermanentTraits, WaveTrait};
use crate::ui::pointer::FallbackCursor;
use crate::units::Faction;

pub struct AudienceDemoPlugin;

impl Plugin for AudienceDemoPlugin {
    fn build(&self, app: &mut App) {
        if std::env::var("JUEGO_SCREENSHOT").is_err() {
            return;
        }
        let demo = std::env::var("JUEGO_DEMO").unwrap_or_default();
        match demo.as_str() {
            "audience" => app.add_systems(Update, receive_a_visitor.run_if(on_frame(DEMO_FRAME))),
            "audience-target" => app.add_systems(
                Update,
                (
                    (build_an_army, receive_the_deserter).run_if(on_frame(DEMO_FRAME)),
                    choose_the_sworn_troops.run_if(on_frame(DEMO_FRAME + 5)),
                ),
            ),
            "seer-marks" => app.add_systems(Update, mark_the_kingdom.run_if(on_frame(DEMO_FRAME))),
            "pacts" => app.add_systems(Update, strike_many_pacts.run_if(on_frame(DEMO_FRAME))),
            _ => app,
        };
    }
}

const DEMO_FRAME: u32 = 30;

fn on_frame(wanted: u32) -> impl FnMut(Local<u32>) -> bool + Clone {
    move |mut frame| {
        *frame += 1;
        *frame == wanted
    }
}

fn plain(pact: Pact) -> PactOffer {
    PactOffer {
        pact,
        drawn: Drawn::Nothing,
    }
}

fn visit(offers: Vec<PactOffer>) -> Audience {
    let visitor = offers[0].pact.visitor();
    Audience {
        visit: Some(Visit { visitor, offers }),
    }
}

fn receive_a_visitor(mut audience: ResMut<Audience>) {
    *audience = visit(vec![plain(Pact::RareShipment), plain(Pact::QuickSale)]);
}

fn build_an_army(mut board: ResMut<Board>) {
    for (lot, kind) in [
        (Lot::new(0, 1), ConstructionKind::Archery),
        (Lot::new(1, 2), ConstructionKind::Lancery),
        (Lot::new(2, 0), ConstructionKind::Tower),
    ] {
        board.place(lot, Construction::at_level(kind, 2));
    }
}

fn receive_the_deserter(mut audience: ResMut<Audience>) {
    let power = PactOffer {
        pact: Pact::StolenPower,
        drawn: Drawn::Power(CardId::ArrowRain),
    };
    *audience = visit(vec![plain(Pact::SwornTroops), power]);
}

fn choose_the_sworn_troops(mut table: ResMut<AudienceTable>) {
    table.option = Some(0);
}

const EMPTY_LOT: Lot = Lot::new(0, 0);

fn mark_the_kingdom(
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut marks: ResMut<SeerMarks>,
    mut cursor: ResMut<FallbackCursor>,
) {
    let (archery, ruin) = (Lot::new(0, 1), Lot::new(2, 0));
    board.place(
        archery,
        Construction::at_level(ConstructionKind::Archery, 2),
    );
    board.ruin(ruin);
    decrees.enact(Decree::Foundations);
    marks.mark(&[archery, EMPTY_LOT, ruin], Promise::Level);
    marks.mark(&[archery], Promise::Double);
    cursor.0 = Some(lot_center(board.size(), EMPTY_LOT));
}

fn strike_many_pacts(
    mut effects: ResMut<RunEffects>,
    mut decrees: ResMut<Decrees>,
    mut permanent: ResMut<PermanentTraits>,
    mut cards: ResMut<PlayerCards>,
) {
    let today = Term::Battle(1);
    for (effect, term) in [
        (RunEffect::DearReroll, Term::days(3, 1)),
        (RunEffect::NoInterest, Term::days(1, 1)),
        (RunEffect::DearWork, Term::NextUse),
        (RunEffect::FewerPowerUses, today),
        (RunEffect::Peace(Faction::Red), Term::Forever),
        (RunEffect::InterestCap, Term::Forever),
    ] {
        effects.grant(effect, term);
    }
    for decree in [
        Decree::Fury,
        Decree::Aegis,
        Decree::Usury,
        Decree::Vanguard,
        Decree::Pay,
        Decree::Martyrs,
    ] {
        decrees.enact(decree);
    }
    for wave_trait in [WaveTrait::Swift, WaveTrait::Profane, WaveTrait::Armored] {
        permanent.add(wave_trait);
    }
    for power in [CardId::ArrowRain, CardId::DivineHeal, CardId::WarCry] {
        cards.collection.take_power(power, 4);
    }
}
