use crate::cards::powers::marks::MarkTexts;
use crate::cards::powers::{Cast, CastField};

pub const MARKS: Option<MarkTexts> = None;

pub fn cast(cast: &Cast, field: &mut CastField) {
    field.damage_enemies(cast.center(), cast.radius(), cast.values.amount);
}
