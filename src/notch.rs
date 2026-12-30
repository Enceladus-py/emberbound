//! How far a phone's camera cut-out and round corners reach into the screen,
//! for the UI to keep clear of ([`Notch`]). iOS tells; elsewhere `?notch=`
//! (`EMBERBOUND_NOTCH`) plays the part, in window pixels, to look at it.

use bevy::prelude::*;
#[cfg(target_os = "ios")]
use bevy::time::common_conditions::on_timer;
use emberbound_core::Notch;

pub(crate) struct NotchPlugin;

impl Plugin for NotchPlugin {
    fn build(&self, app: &mut App) {
        let set =
            crate::query::setting("notch", "EMBERBOUND_NOTCH").and_then(|notch| notch.trim().parse().ok());
        app.insert_resource(Notch(set.unwrap_or(0.0)));
        // It is known only once the window is up, and may change as the phone turns.
        #[cfg(target_os = "ios")]
        app.add_systems(PreUpdate, ask.run_if(on_timer(std::time::Duration::from_millis(500))));
    }
}

#[cfg(target_os = "ios")]
fn ask(mut notch: ResMut<Notch>) {
    notch.set_if_neq(Notch(emberbound_core::ios::notch()));
}
