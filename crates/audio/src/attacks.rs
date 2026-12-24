//! Which sounds the hero's blows make: a swing for each way a weapon
//! strikes, and what it meets (#467).

use emberbound_domain::roster::WeaponId;
use emberbound_sound::SoundId;

/// The sound of a blow of `weapon`; `None` for the Dragon Whistle, which
/// strikes nothing itself.
pub(crate) fn swing(weapon: WeaponId) -> Option<SoundId> {
    use WeaponId::*;
    Some(match weapon {
        Longsword | Katana => SoundId::BladeSwing,
        TwinDaggers | ThrowingKnives => SoundId::LightSwing,
        Greatsword | Halberd | Warhammer => SoundId::HeavySwing,
        Spear | BoneStaff => SoundId::Thrust,
        ShieldMace => SoundId::ShieldBash,
        ChainFlail => SoundId::FlailSwing,
        Longbow => SoundId::BowShot,
        Crossbow => SoundId::CrossbowShot,
        Glaive => SoundId::GlaiveThrow,
        EmberStaff | MeteorRod => SoundId::EmberCast,
        FlameTome => SoundId::FlameBreath,
        DragonWhistle => return None,
    })
}

/// The sound of `weapon` striking something.
pub(crate) fn hit(weapon: WeaponId) -> SoundId {
    use WeaponId::*;
    match weapon {
        BoneStaff | ShieldMace | Warhammer | ChainFlail | Crossbow => SoundId::BluntHit,
        // Her dragon's fire does the Whistle's work.
        EmberStaff | MeteorRod | FlameTome | DragonWhistle => SoundId::FireHit,
        _ => SoundId::BladeHit,
    }
}

/// Seconds between two hits heard, at least, and until a hit is heard in full
/// again: a horde burning on every step murmurs instead of rattling.
const HIT_GAP: f32 = 0.07;
const HIT_FULL: f32 = 0.3;
/// How loud the quickest hits are.
const HIT_QUIETEST: f32 = 0.45;

/// How loud a hit is `since` seconds after the last one heard, if it is.
pub(crate) fn hit_loudness(since: f32) -> Option<f32> {
    (since >= HIT_GAP).then(|| {
        let rested = ((since - HIT_GAP) / (HIT_FULL - HIT_GAP)).min(1.0);
        HIT_QUIETEST + (1.0 - HIT_QUIETEST) * rested
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_blow_is_an_attack_sound() {
        for &weapon in WeaponId::ALL {
            assert!(swing(weapon).is_none_or(SoundId::attack), "{weapon:?}");
            assert!(hit(weapon).attack(), "{weapon:?}");
        }
    }

    #[test]
    fn hits_in_quick_succession_are_quieter() {
        assert_eq!(hit_loudness(0.0), None);
        assert_eq!(hit_loudness(5.0), Some(1.0));
        let quick = hit_loudness(0.1).unwrap();
        assert!(quick > 0.4 && quick < hit_loudness(0.2).unwrap());
    }
}
