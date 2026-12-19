use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Role {
    #[default]
    Common,
    Besieger,
    Runner,
}

impl Role {
    pub fn clash_weight(self, own: f32, lightest: f32) -> f32 {
        match self {
            Role::Runner => lightest,
            Role::Common | Role::Besieger => own,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cornered_runners_push_as_lightly_as_an_archer() {
        assert_eq!(Role::Runner.clash_weight(6.0, 1.0), 1.0);
        assert_eq!(Role::Common.clash_weight(3.0, 1.0), 3.0);
        assert_eq!(Role::Besieger.clash_weight(6.0, 1.0), 6.0);
    }
}
