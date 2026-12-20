//! The hero's combo: blows struck one after another, with no pause between
//! them, build a chain, and every [`Combo::every`]-th blow of a chain is a
//! finisher, struck harder and further ([`Combo::finish`]). A pause in
//! attacking breaks the chain: once the weapon has stood ready for longer
//! than [`Combo::break_seconds`] without a blow, the next blow starts a new
//! one.
//!
//! The numbers are data (`patterns.combo` in `assets/data/heroes.ron`); the
//! chain is gameplay state, kept by the swing (`combat`) and reset when a
//! run starts.

use serde::{Deserialize, Serialize};

use crate::combat::AttackProfile;

/// How the combo builds and what its finisher does.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combo {
    /// Every n-th blow of an unbroken chain is a finisher (0: never).
    #[serde(default = "Combo::default_every")]
    pub every: u32,
    /// The finisher deals this many times the blow's damage.
    #[serde(default = "Combo::default_damage")]
    pub damage: f32,
    /// The finisher throws back this many times as hard.
    #[serde(default = "Combo::default_knockback")]
    pub knockback: f32,
    /// The finisher reaches this many times as far (an arc's, a thrust's or
    /// a cone's reach, a ground blow's impact), and is drawn that much
    /// larger.
    #[serde(default = "Combo::default_reach")]
    pub reach: f32,
    /// Seconds the weapon may stand ready without a blow before the chain
    /// breaks.
    #[serde(default = "Combo::default_break_seconds")]
    pub break_seconds: f32,
}

impl Combo {
    fn default_every() -> u32 {
        3
    }
    fn default_damage() -> f32 {
        1.6
    }
    fn default_knockback() -> f32 {
        1.5
    }
    fn default_reach() -> f32 {
        1.2
    }
    fn default_break_seconds() -> f32 {
        0.5
    }

    /// `attack` struck as a finisher: harder, and thrown back harder.
    pub fn finish(&self, attack: AttackProfile) -> AttackProfile {
        AttackProfile {
            damage: attack.damage * self.damage,
            knockback: attack.knockback * self.knockback,
            ..attack
        }
    }
}

impl Default for Combo {
    fn default() -> Self {
        Self {
            every: Self::default_every(),
            damage: Self::default_damage(),
            knockback: Self::default_knockback(),
            reach: Self::default_reach(),
            break_seconds: Self::default_break_seconds(),
        }
    }
}

/// A chain of blows in the making.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ComboChain {
    /// Blows struck since the chain began.
    blows: u32,
    /// Seconds the weapon has stood ready without a blow.
    idle: f32,
}

impl ComboChain {
    /// The weapon stood ready for `seconds` and no blow came: past the
    /// combo's `break_seconds` in all, the chain breaks.
    pub fn rest(&mut self, seconds: f32, combo: &Combo) {
        // Held at just past the break, so a long rest never grows without end.
        self.idle = (self.idle + seconds).min(combo.break_seconds + 1.0);
        if self.idle > combo.break_seconds {
            self.blows = 0;
        }
    }

    /// One more blow of the chain: whether it is the finisher. A finisher
    /// ends the chain, and the blow after it starts a new one.
    pub fn blow(&mut self, combo: &Combo) -> bool {
        self.idle = 0.0;
        if combo.every == 0 {
            return false;
        }
        self.blows += 1;
        if self.blows >= combo.every {
            self.blows = 0;
            return true;
        }
        false
    }

    /// Blows struck in the chain so far (0 once a finisher ended it or a
    /// pause broke it).
    pub fn blows(&self) -> u32 {
        self.blows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_third_blow_of_a_chain_is_a_finisher() {
        let combo = Combo::default();
        let mut chain = ComboChain::default();
        let finishers: Vec<bool> = (0..9).map(|_| chain.blow(&combo)).collect();
        assert_eq!(finishers, [false, false, true, false, false, true, false, false, true]);
    }

    #[test]
    fn a_pause_in_attacking_breaks_the_chain() {
        let combo = Combo::default();
        let mut chain = ComboChain::default();
        chain.blow(&combo);
        chain.blow(&combo);
        // Ready but not striking, just under the break: the chain holds.
        chain.rest(combo.break_seconds * 0.9, &combo);
        assert_eq!(chain.blows(), 2);
        assert!(chain.blow(&combo), "the third blow still finishes");
        chain.blow(&combo);
        chain.blow(&combo);
        chain.rest(combo.break_seconds * 0.6, &combo);
        chain.rest(combo.break_seconds * 0.6, &combo);
        assert_eq!(chain.blows(), 0, "broken");
        assert!(!chain.blow(&combo), "a new chain starts");
    }

    #[test]
    fn a_blow_clears_the_rest_before_it() {
        let combo = Combo::default();
        let mut chain = ComboChain::default();
        chain.rest(combo.break_seconds * 0.9, &combo);
        chain.blow(&combo);
        chain.rest(combo.break_seconds * 0.9, &combo);
        chain.blow(&combo);
        assert!(chain.blow(&combo), "short pauses between blows never add up");
    }

    #[test]
    fn a_combo_of_zero_never_finishes() {
        let combo = Combo { every: 0, ..Combo::default() };
        let mut chain = ComboChain::default();
        assert!((0..10).all(|_| !chain.blow(&combo)));
    }

    #[test]
    fn a_finisher_strikes_harder() {
        let combo = Combo::default();
        let attack = AttackProfile::flat(10.0, 100.0);
        let finished = combo.finish(attack);
        assert_eq!(finished.damage, 10.0 * combo.damage);
        assert_eq!(finished.knockback, 100.0 * combo.knockback);
        assert_eq!(finished.crit_chance, attack.crit_chance);
    }
}
