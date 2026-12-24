use crate::cards::power_force::healed_by_power;
use crate::cards::powers::marks::MarkTexts;
use crate::cards::powers::{Cast, CastField, in_area};
use crate::units::Team;

pub const MARKS: Option<MarkTexts> = None;

pub fn cast(cast: &Cast, field: &mut CastField) {
    let healing = &field.healing;
    for (_, team, transform, mut defenses) in field.units.iter_mut() {
        let inside = in_area(
            cast.center(),
            cast.radius(),
            transform.translation.truncate(),
        );
        let Some(shield) = defenses.shield.as_mut() else {
            continue;
        };
        if *team == Team::Player && inside && healing.reaches(*defenses.health, **shield) {
            let amount = healed_by_power(
                defenses.health.max,
                cast.strength,
                &field.balance.cards.powers,
            );
            healing.mend(&mut defenses.health, shield, amount);
        }
    }
}
