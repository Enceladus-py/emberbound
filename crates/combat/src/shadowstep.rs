//! The Duelist's Shadowstep: as `world` dashes the hero through the horde
//! (unhurt, under the dash's mercy frames), their next hit is primed to
//! land as a critical hit. The priming lasts until a blow strikes something
//! (a swing that meets nothing keeps it; a shot or a meteor carries it away
//! with it, a Crescent Wave included), and a second Shadowstep before then
//! does not stack. A Shadowstep taken on the same step as a swing primes
//! that very swing. Everything a primed blow strikes is a sure crit: every
//! enemy on a stab's line, its slam and its Crescent Wave.

use bevy::prelude::*;
use emberbound_core::SignatureUsed;
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::roster::Signature;

/// Whether the hero's next hit is a sure critical hit.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct Primed(bool);

pub fn reset(mut primed: ResMut<Primed>) {
    *primed = Primed::default();
}

/// Primes the next hit when the hero shadowsteps.
pub fn prime(mut used: MessageReader<SignatureUsed>, mut primed: ResMut<Primed>) {
    if used.read().any(|used| used.signature == Signature::Shadowstep) {
        primed.0 = true;
    }
}

impl Primed {
    /// The blow's `attack`, made a sure critical hit if the next hit is
    /// primed. Leaves the priming in place: see [`Primed::spend`].
    pub(crate) fn apply(&self, attack: AttackProfile) -> AttackProfile {
        if self.0 { AttackProfile { crit_chance: 1.0, ..attack } } else { attack }
    }

    /// Spends the priming, once a primed blow has struck.
    pub(crate) fn spend(&mut self) {
        self.0 = false;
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
    fn a_shadowstep_makes_only_the_next_hit_critical() {
        let mut app = app();
        use_signature(&mut app, Signature::Shadowstep);
        let mut primed = app.world_mut().resource_mut::<Primed>();

        assert_eq!(primed.apply(BLOW), AttackProfile { crit_chance: 1.0, ..BLOW });
        assert_eq!(primed.apply(BLOW).crit_chance, 1.0, "until a blow strikes");
        primed.spend();
        assert_eq!(primed.apply(BLOW), BLOW, "spent on the hit");
    }

    #[test]
    fn other_signatures_prime_nothing() {
        let mut app = app();
        use_signature(&mut app, Signature::Dash);
        use_signature(&mut app, Signature::FlameNova);
        assert_eq!(app.world().resource::<Primed>().apply(BLOW), BLOW);
    }
}
