//! The Duelist's Shadowstep: as `world` dashes the hero through the horde
//! (unhurt, under the dash's mercy frames), their next blow is primed to
//! land as a critical hit. The priming lasts until that blow, whenever it
//! comes, and a second Shadowstep before it does not stack.

use bevy::prelude::*;
use emberbound_core::SignatureUsed;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::roster::Signature;

/// Whether the hero's next blow is a sure critical hit.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct Primed(bool);

pub fn reset(mut primed: ResMut<Primed>) {
    *primed = Primed::default();
}

/// Primes the next blow when the hero shadowsteps.
pub fn prime(mut used: MessageReader<SignatureUsed>, mut primed: ResMut<Primed>) {
    if used.read().any(|used| used.signature == Signature::Shadowstep) {
        primed.0 = true;
    }
}

impl Primed {
    /// The blow's `attack`, made a sure critical hit if the next blow was
    /// primed. Spends the priming.
    pub(crate) fn spend(&mut self, attack: AttackProfile) -> AttackProfile {
        if std::mem::take(&mut self.0) { AttackProfile { crit_chance: 1.0, ..attack } } else { attack }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<SignatureUsed>()
            .init_resource::<Primed>()
            .add_systems(Update, prime);
        app
    }

    fn use_signature(app: &mut App, signature: Signature) {
        app.world_mut().write_message(SignatureUsed { signature, origin: Vec2::ZERO, aim: Vec2::X });
        app.update();
    }

    const BLOW: AttackProfile =
        AttackProfile { damage: 7.0, crit_chance: 0.15, crit_multiplier: 2.2, knockback: 50.0 };

    #[test]
    fn a_shadowstep_makes_only_the_next_blow_critical() {
        let mut app = app();
        use_signature(&mut app, Signature::Shadowstep);
        let mut primed = app.world_mut().resource_mut::<Primed>();

        assert_eq!(primed.spend(BLOW), AttackProfile { crit_chance: 1.0, ..BLOW });
        assert_eq!(primed.spend(BLOW), BLOW, "spent on the first blow");
    }

    #[test]
    fn other_signatures_prime_nothing() {
        let mut app = app();
        use_signature(&mut app, Signature::Dash);
        use_signature(&mut app, Signature::FlameNova);
        assert_eq!(app.world_mut().resource_mut::<Primed>().spend(BLOW), BLOW);
    }
}
