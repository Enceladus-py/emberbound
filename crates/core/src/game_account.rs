//! The player's account at the phone's game service, as it passes between the
//! screens that show it (`ui`) and the app, which talks to the service
//! (`emberbound_domain::game_account`).

use bevy::prelude::*;
use emberbound_domain::game_account::Service;

/// What the app knows of it. Whether the player wants it linked is in their
/// profile (`Settings::game_account`).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GameAccount {
    /// Which service this phone has. None on the web, on a computer, and in a
    /// build without the game's entry there: no screen speaks of it then.
    pub service: Option<Service>,
    pub standing: Standing,
}

/// How the account stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Standing {
    #[default]
    NotLinked,
    /// The service was asked, and has not answered yet.
    Linking,
    /// Signed in: the service hears of achievements.
    Linked,
    /// It said no, or could not be reached. Asked again on the way back to
    /// the camp and at the next start, if the player had linked it before.
    Failed,
}

/// Written by `ui`: what the player wants of it.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountAsk {
    Link,
    Unlink,
    /// See the achievements at the service.
    Show,
}
