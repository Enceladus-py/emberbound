//! Ports: abstractions the domain depends on and outer layers implement.

use crate::achievements::AchievementId;

/// Source of randomness. The domain never picks a concrete generator.
pub trait RandomSource {
    /// Uniform value in `[0, 1)`.
    fn next_f32(&mut self) -> f32;

    /// Uniform value in `[lo, hi)`.
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }

    /// `true` with probability `p`.
    fn chance(&mut self, p: f32) -> bool {
        self.next_f32() < p
    }

    /// Uniform index in `0..len` (`0` when `len` is zero).
    fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            return 0;
        }
        ((self.next_f32() * len as f32) as usize).min(len - 1)
    }
}

/// What a [`Store`] made of an ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreReply {
    /// This platform has no store or ads (the web build), or not now.
    Unavailable,
    /// The platform took the ask; it answers later, once the player has
    /// paid or watched (or given up).
    Pending,
}

/// The platform's shop and rewarded ads, so mobile purchase and ad SDKs can
/// plug in later without touching gameplay (#64, #76). Nothing real-money
/// buys gameplay power.
pub trait Store {
    /// Asks to buy the product with this store id.
    fn purchase(&mut self, product: &str) -> StoreReply;

    /// Asks to show a rewarded ad (one revive's worth, say).
    fn show_rewarded_ad(&mut self) -> StoreReply;
}

/// The store of a platform without one: every ask is unavailable.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoStore;

impl Store for NoStore {
    fn purchase(&mut self, _product: &str) -> StoreReply {
        StoreReply::Unavailable
    }

    fn show_rewarded_ad(&mut self) -> StoreReply {
        StoreReply::Unavailable
    }
}

/// The platform's achievements (Google Play Games, Game Center: #143), so
/// a platform SDK can plug in later without touching gameplay. The game
/// keeps its own record in the profile and tells the port what changed;
/// both calls do nothing by default.
pub trait Achievements {
    /// The achievement was unlocked.
    fn unlock(&mut self, _id: AchievementId) {}

    /// A counter achievement has got to `progress` (of the target its
    /// condition names).
    fn set_progress(&mut self, _id: AchievementId, _progress: u64) {}
}

/// The achievements of a platform without any: every call does nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoAchievements;

impl Achievements for NoAchievements {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_platform_achievements_every_call_does_nothing() {
        let mut port: Box<dyn Achievements> = Box::new(NoAchievements);
        port.unlock(AchievementId::FirstSteps);
        port.set_progress(AchievementId::MonsterBane, 10);
    }

    #[test]
    fn without_a_store_nothing_is_on_sale() {
        let mut store: Box<dyn Store> = Box::new(NoStore);
        assert_eq!(store.purchase("scales_small"), StoreReply::Unavailable);
        assert_eq!(store.show_rewarded_ad(), StoreReply::Unavailable);
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::RandomSource;

    /// Small deterministic generator for unit tests.
    pub struct TestRng(pub u64);

    impl RandomSource for TestRng {
        fn next_f32(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    /// Always returns the same value.
    pub struct Fixed(pub f32);

    impl RandomSource for Fixed {
        fn next_f32(&mut self) -> f32 {
            self.0
        }
    }
}
