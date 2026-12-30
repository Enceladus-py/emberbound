//! Which sounds the hero's blows make: a swing for each way a weapon
//! strikes, and what it meets (#467).

use emberbound_domain::roster::WeaponId;
use emberbound_sound::SoundId;

/// The sound of a blow of `weapon` and how high it is played, for no two
/// weapons are the same weight; `None` for the Dragon Whistle, which strikes
/// nothing itself.
pub(crate) fn swing(weapon: WeaponId) -> Option<(SoundId, f32)> {
    use WeaponId::*;
    Some(match weapon {
        Longsword => (SoundId::BladeSwing, 1.0),
        Katana => (SoundId::BladeSwing, 1.14),
        TwinDaggers => (SoundId::LightSwing, 1.0),
        ThrowingKnives => (SoundId::LightSwing, 1.1),
        Greatsword => (SoundId::HeavySwing, 1.0),
        Halberd => (SoundId::HeavySwing, 1.12),
        Warhammer => (SoundId::HeavySwing, 0.88),
        Spear => (SoundId::Thrust, 1.05),
        BoneStaff => (SoundId::Thrust, 0.86),
        ShieldMace => (SoundId::ShieldBash, 1.0),
        ChainFlail => (SoundId::FlailSwing, 1.0),
        Longbow => (SoundId::BowShot, 1.0),
        Crossbow => (SoundId::CrossbowShot, 1.0),
        Glaive => (SoundId::GlaiveThrow, 1.0),
        EmberStaff => (SoundId::EmberCast, 1.0),
        MeteorRod => (SoundId::EmberCast, 0.84),
        FlameTome => (SoundId::FlameBreath, 1.0),
        DragonWhistle => return None,
    })
}

/// The sound of `weapon` striking something, and how high it is played.
pub(crate) fn hit(weapon: WeaponId) -> (SoundId, f32) {
    use WeaponId::*;
    match weapon {
        TwinDaggers | ThrowingKnives => (SoundId::BladeHit, 1.14),
        Katana | Longbow => (SoundId::BladeHit, 1.07),
        Greatsword | Halberd => (SoundId::BladeHit, 0.86),
        Longsword | Spear | Glaive => (SoundId::BladeHit, 1.0),
        Crossbow => (SoundId::BluntHit, 1.12),
        BoneStaff | ShieldMace | ChainFlail => (SoundId::BluntHit, 1.0),
        Warhammer => (SoundId::BluntHit, 0.86),
        MeteorRod => (SoundId::FireHit, 0.86),
        // Her dragon's fire does the Whistle's work.
        EmberStaff | FlameTome | DragonWhistle => (SoundId::FireHit, 1.0),
    }
}

/// Seconds between two hits heard, at least, and until a hit is heard in full
/// again: a horde burning on every step murmurs instead of rattling.
const HIT_GAP: f32 = 0.07;
const HIT_FULL: f32 = 0.3;
/// How loud the quickest hits are.
const HIT_QUIETEST: f32 = 0.45;
/// The same for critical hits, which stay loud.
const CRITICAL_GAP: f32 = 0.13;
const CRITICAL_QUIETEST: f32 = 0.8;

/// How loud a hit is `since` seconds after the last one heard, if it is.
pub(crate) fn hit_loudness(since: f32) -> Option<f32> {
    loudness_after(since, HIT_GAP, HIT_QUIETEST)
}

fn loudness_after(since: f32, gap: f32, quietest: f32) -> Option<f32> {
    (since >= gap).then(|| {
        let rested = ((since - gap) / (HIT_FULL - gap)).min(1.0);
        quietest + (1.0 - quietest) * rested
    })
}

/// How long the ear remembers a blow, how many it takes before they begin to
/// tire it, how much each one more does, and how quiet they get at most.
const PACE_SECONDS: f32 = 1.2;
const PACE_FREE: f32 = 3.0;
const PACE_STEP: f32 = 0.08;
const PACE_QUIETEST: f32 = 0.6;

/// The same sort of sound over and over: the longer it goes on without a
/// pause, the further it steps back.
#[derive(Default)]
pub(crate) struct Pace {
    heard: f32,
    at: f32,
}

impl Pace {
    /// One more at `now` seconds: how loud it is.
    pub(crate) fn beat(&mut self, now: f32) -> f32 {
        self.heard = self.heard * (-(now - self.at).max(0.0) / PACE_SECONDS).exp() + 1.0;
        self.at = now;
        (1.0 - PACE_STEP * (self.heard - PACE_FREE).max(0.0)).max(PACE_QUIETEST)
    }
}

/// Which of the hits that land are heard, and how loud.
#[derive(Default)]
pub(crate) struct Hits {
    last: Option<f32>,
    last_critical: Option<f32>,
    pace: Pace,
}

impl Hits {
    /// Blows landing at `now`, a critical one among them if `critical`:
    /// whether a critical or a plain hit is heard, and how loud.
    pub(crate) fn land(&mut self, now: f32, critical: bool) -> Option<(bool, f32)> {
        let since = |last: Option<f32>| last.map_or(f32::MAX, |last| now - last);
        // A critical hit waits for no plain one.
        let heavy = loudness_after(since(self.last_critical), CRITICAL_GAP, CRITICAL_QUIETEST);
        if let Some(loudness) = heavy.filter(|_| critical) {
            (self.last, self.last_critical) = (Some(now), Some(now));
            return Some((true, loudness));
        }
        let loudness = hit_loudness(since(self.last))?;
        self.last = Some(now);
        Some((false, loudness * self.pace.beat(now)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_blow_is_an_attack_sound() {
        for &weapon in WeaponId::ALL {
            assert!(swing(weapon).is_none_or(|(id, _)| id.attack()), "{weapon:?}");
            assert!(hit(weapon).0.attack(), "{weapon:?}");
        }
    }

    #[test]
    fn hits_in_quick_succession_are_quieter() {
        assert_eq!(hit_loudness(0.0), None);
        assert_eq!(hit_loudness(5.0), Some(1.0));
        let quick = hit_loudness(0.1).unwrap();
        assert!(quick > 0.4 && quick < hit_loudness(0.2).unwrap());
    }

    #[test]
    fn steady_blows_step_back_and_come_back_after_a_pause() {
        // As many a second as the Longsword's: hardly any quieter.
        let mut pace = Pace::default();
        let sword: Vec<f32> = (0..30).map(|blow| pace.beat(blow as f32 * 0.42)).collect();
        assert!(sword[0] == 1.0 && sword[29] > 0.9, "{sword:?}");
        // The Flame Tome's breath, without end.
        let mut pace = Pace::default();
        let tome: Vec<f32> = (0..60).map(|blow| pace.beat(blow as f32 * 0.15)).collect();
        assert!(tome[59] < 0.75 && tome[59] >= PACE_QUIETEST, "{tome:?}");
        assert_eq!(pace.beat(30.0), 1.0, "rested");
    }

    #[test]
    fn a_critical_hit_stands_out_of_a_flurry() {
        let mut hits = Hits::default();
        let mut plain = 0.0;
        for blow in 0..40 {
            if let Some((critical, loudness)) = hits.land(blow as f32 * 0.05, false) {
                assert!(!critical);
                plain = loudness;
            }
        }
        // Right after a plain hit, when another would not be heard at all.
        assert_eq!(hits.land(1.96, false), None);
        assert_eq!(hits.land(1.96, true), Some((true, 1.0)));
        assert!(plain < 0.6);
        // One on top of the other is a plain hit's business again.
        assert_eq!(hits.land(2.0, true), None);
        let (critical, loudness) = hits.land(2.1, true).unwrap();
        assert!(critical && loudness > plain * 1.3);
    }
}
