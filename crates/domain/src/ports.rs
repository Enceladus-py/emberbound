//! Ports: abstractions the domain depends on and outer layers implement.

use crate::game_account::{Mark, Service};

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

/// Whether the player is signed in at the phone's game service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignIn {
    /// Not signed in, or the service can't be had.
    #[default]
    Out,
    /// Asked, and not answered yet.
    Asking,
    In,
}

/// The player's account at the phone's game service (Google Play Games, Game
/// Center: #143). A platform without one has no such port. Only a player who
/// linked the game is ever signed in, and nothing is told before that.
pub trait GameService {
    /// Which one this phone has.
    fn service(&self) -> Service;

    /// Signs the player in. `asked` when they just pressed the button, so that
    /// the service may show its own screens; else it only looks whether they
    /// still are.
    fn sign_in(&mut self, asked: bool);

    fn signed_in(&mut self) -> SignIn;

    /// The player took the link back. Neither service lets a game sign a player
    /// out, so this only stops what was asked and not answered yet.
    fn forget(&mut self) {}

    /// Tells how achievements stand. Telling the same again changes nothing.
    fn report(&mut self, marks: &[Mark]);

    /// Opens the service's own list of the game's achievements.
    fn show(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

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
