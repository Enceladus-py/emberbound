//! The player's account at the phone's game service (#143), as the app talks
//! to it: Google Play Games on Android (`PlayGamesAccount`, mobile/android),
//! Game Center on iOS (`emberbound_core::game_center`).
//!
//! It is the player's choice. Until they press Link, in Settings or over the
//! achievements, nothing of the service runs and nothing is told. Once linked
//! they are signed in at each start, and if that failed again on the way back
//! to the camp, and the service hears how their achievements stand
//! (`emberbound_domain::game_account`): all that changed since it was last
//! told, so what was earned before, or offline, gets there too. Presentation
//! only: nothing here reaches a run.
//!
//! A platform without such a service, a build without the game's entry there
//! and the test edition have no [`GameServicePort`], and no screen offers it.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use emberbound_core::{AccountAsk, GameAccount, GameState, PlayerProfile, Standing, Tuning};
use emberbound_domain::achievements::AchievementId;
use emberbound_domain::game_account::{Mark, marks};
use emberbound_domain::ports::{GameService, SignIn};

/// How often the service is asked whether the player is still signed in.
const LOOK_EVERY: Duration = Duration::from_millis(500);

pub struct GameAccountPlugin;

impl Plugin for GameAccountPlugin {
    fn build(&self, app: &mut App) {
        let tried_out = app.world().get_resource::<crate::Edition>() == Some(&crate::Edition::Test);
        if !tried_out
            && !app.world().contains_resource::<GameServicePort>()
            && let Some(service) = device::service()
        {
            app.insert_resource(GameServicePort(service));
        }
        app.init_resource::<GameAccount>()
            .init_resource::<Told>()
            .add_message::<AccountAsk>()
            .add_systems(Startup, start.run_if(resource_exists::<GameServicePort>))
            .add_systems(OnEnter(GameState::MainMenu), try_again.run_if(resource_exists::<GameServicePort>))
            .add_systems(
                Update,
                // While a run cut short plays over, the profile is a stand-in.
                (take_asks, look, tell)
                    .chain()
                    .run_if(resource_exists::<GameServicePort>)
                    .run_if(not(emberbound_core::catching_up)),
            );
    }
}

/// This phone's game service.
#[derive(Resource)]
pub struct GameServicePort(pub Box<dyn GameService + Send + Sync>);

/// How far each achievement was when the service last heard of it.
#[derive(Resource, Default)]
struct Told(BTreeMap<AchievementId, u64>);

fn start(mut port: ResMut<GameServicePort>, profile: Res<PlayerProfile>, mut account: ResMut<GameAccount>) {
    account.service = Some(port.0.service());
    if profile.settings.game_account {
        port.0.sign_in(false);
        account.standing = Standing::Linking;
    }
}

/// Who was offline as the game started is signed in once back in the camp.
fn try_again(
    mut port: ResMut<GameServicePort>,
    profile: Res<PlayerProfile>,
    mut account: ResMut<GameAccount>,
) {
    if profile.settings.game_account && account.standing == Standing::Failed {
        port.0.sign_in(false);
        account.standing = Standing::Linking;
    }
}

fn take_asks(
    mut asks: MessageReader<AccountAsk>,
    mut port: ResMut<GameServicePort>,
    mut profile: ResMut<PlayerProfile>,
    mut account: ResMut<GameAccount>,
) {
    for ask in asks.read() {
        match ask {
            AccountAsk::Link => {
                // Kept at once: should the service need the game to start anew
                // to show its screen, the next start signs in.
                profile.settings.game_account = true;
                port.0.sign_in(true);
                account.standing = Standing::Linking;
            }
            AccountAsk::Unlink => {
                port.0.forget();
                profile.settings.game_account = false;
                account.standing = Standing::NotLinked;
            }
            AccountAsk::Show if account.standing == Standing::Linked => port.0.show(),
            AccountAsk::Show => {}
        }
    }
}

/// Follows how the sign-in stands, for as long as the game is linked.
fn look(
    time: Res<Time<Real>>,
    mut next: Local<Duration>,
    mut port: ResMut<GameServicePort>,
    profile: Res<PlayerProfile>,
    mut account: ResMut<GameAccount>,
    mut told: ResMut<Told>,
) {
    if !profile.settings.game_account || time.elapsed() < *next {
        return;
    }
    *next = time.elapsed() + LOOK_EVERY;
    let standing = match port.0.signed_in() {
        SignIn::In => Standing::Linked,
        SignIn::Asking => Standing::Linking,
        SignIn::Out => Standing::Failed,
    };
    if account.standing != standing {
        account.standing = standing;
        // Whoever signs in next, perhaps another player, hears it all.
        told.0.clear();
    }
}

/// Tells the service what it has not heard yet.
fn tell(
    mut port: ResMut<GameServicePort>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    account: Res<GameAccount>,
    mut told: ResMut<Told>,
) {
    if account.standing != Standing::Linked || !(profile.is_changed() || account.is_changed()) {
        return;
    }
    let news: Vec<Mark> = marks(&tuning.achievements, &profile)
        .into_iter()
        .filter(|mark| told.0.get(&mark.id).is_none_or(|&before| mark.now > before))
        .collect();
    if !news.is_empty() {
        told.0.extend(news.iter().map(|mark| (mark.id, mark.now)));
        port.0.report(&news);
    }
}

/// Google Play Games, through the activity (`PlayGamesAccount`).
#[cfg(target_os = "android")]
mod device {
    use emberbound_core::activity;
    use emberbound_domain::game_account::{Mark, Service, play_name};
    use emberbound_domain::ports::{GameService, SignIn};

    struct PlayGames;

    /// The activity has an account only where the build has the game's IDs.
    pub fn service() -> Option<Box<dyn GameService + Send + Sync>> {
        activity::take("gameAccount").map(|_| Box::new(PlayGames) as _)
    }

    impl GameService for PlayGames {
        fn service(&self) -> Service {
            Service::PlayGames
        }

        fn sign_in(&mut self, asked: bool) {
            activity::call("linkGames", Some(asked.into()));
        }

        fn signed_in(&mut self) -> SignIn {
            match activity::take("gameAccount").as_deref() {
                Some("in") => SignIn::In,
                Some("asking") => SignIn::Asking,
                _ => SignIn::Out,
            }
        }

        /// A line each: the name, how far, and of how many.
        fn report(&mut self, marks: &[Mark]) {
            let line = |mark: &Mark| format!("{} {} {}", play_name(mark.id), mark.now, mark.target);
            let lines: Vec<String> = marks.iter().map(line).collect();
            activity::send("reportGames", &lines.join("\n"));
        }

        fn show(&mut self) {
            activity::call("showGames", None);
        }
    }
}

/// Game Center, in a build signed for it (docs/mobile.md): Apple refuses any
/// other.
#[cfg(target_os = "ios")]
mod device {
    use emberbound_core::game_center;
    use emberbound_domain::game_account::{Mark, Service};
    use emberbound_domain::ports::{GameService, SignIn};

    struct GameCenter;

    pub fn service() -> Option<Box<dyn GameService + Send + Sync>> {
        let offered = option_env!("ALAZAR_GAME_CENTER").is_some_and(|set| !set.is_empty());
        offered.then(|| Box::new(GameCenter) as _)
    }

    impl GameService for GameCenter {
        fn service(&self) -> Service {
            Service::GameCenter
        }

        fn sign_in(&mut self, asked: bool) {
            game_center::sign_in(asked);
        }

        fn signed_in(&mut self) -> SignIn {
            game_center::signed_in()
        }

        fn forget(&mut self) {
            game_center::forget();
        }

        fn report(&mut self, marks: &[Mark]) {
            let of = |mark: &Mark| (mark.id.slug().to_owned(), mark.percent());
            game_center::report(marks.iter().map(of).collect());
        }

        fn show(&mut self) {
            game_center::show();
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod device {
    use emberbound_domain::ports::GameService;

    pub fn service() -> Option<Box<dyn GameService + Send + Sync>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, MutexGuard};

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::game_account::Service;
    use emberbound_domain::profile::Profile;

    use super::*;

    /// A service that answers as the test says and writes down what it hears.
    #[derive(Clone, Default)]
    struct Stand(Arc<Mutex<Heard>>);

    #[derive(Default)]
    struct Heard {
        signed_in: SignIn,
        sign_ins: Vec<bool>,
        marks: Vec<Mark>,
        shown: u32,
    }

    impl Stand {
        fn heard(&self) -> MutexGuard<'_, Heard> {
            self.0.lock().unwrap()
        }
    }

    impl GameService for Stand {
        fn service(&self) -> Service {
            Service::PlayGames
        }

        fn sign_in(&mut self, asked: bool) {
            self.heard().sign_ins.push(asked);
        }

        fn signed_in(&mut self) -> SignIn {
            self.heard().signed_in
        }

        fn report(&mut self, marks: &[Mark]) {
            self.heard().marks.extend(marks);
        }

        fn show(&mut self) {
            self.heard().shown += 1;
        }
    }

    fn app(stand: &Stand, profile: Profile) -> App {
        let mut app = crate::headless_gameplay();
        app.insert_resource(PlayerProfile(profile))
            .insert_resource(GameServicePort(Box::new(stand.clone())))
            .insert_resource(TimeUpdateStrategy::ManualDuration(LOOK_EVERY))
            .add_plugins(GameAccountPlugin);
        app.update();
        app
    }

    fn ask(app: &mut App, ask: AccountAsk) {
        app.world_mut().write_message(ask);
        app.update();
    }

    fn standing(app: &App) -> Standing {
        app.world().resource::<GameAccount>().standing
    }

    fn linked(app: &App) -> bool {
        app.world().resource::<PlayerProfile>().settings.game_account
    }

    fn seasoned() -> Profile {
        let mut profile = Profile::default();
        profile.stats.kills = 400;
        profile.unlock_achievement(AchievementId::FirstVictory, 1);
        profile
    }

    #[test]
    fn nothing_is_asked_or_told_before_the_player_links_it() {
        let stand = Stand::default();
        stand.heard().signed_in = SignIn::In;
        let mut app = app(&stand, seasoned());
        for _ in 0..5 {
            app.update();
        }
        ask(&mut app, AccountAsk::Show);
        let heard = stand.heard();
        assert!(heard.sign_ins.is_empty() && heard.marks.is_empty() && heard.shown == 0);
        assert_eq!(app.world().resource::<GameAccount>().service, Some(Service::PlayGames), "but offered");
        assert_eq!(standing(&app), Standing::NotLinked);
    }

    #[test]
    fn linking_tells_all_there_is_once_and_then_only_what_is_new() {
        let stand = Stand::default();
        let mut app = app(&stand, seasoned());
        stand.heard().signed_in = SignIn::Asking;
        ask(&mut app, AccountAsk::Link);
        assert_eq!(stand.heard().sign_ins, [true]);
        assert_eq!(standing(&app), Standing::Linking);
        assert!(stand.heard().marks.is_empty());

        stand.heard().signed_in = SignIn::In;
        app.update();
        assert_eq!(standing(&app), Standing::Linked);
        let told = std::mem::take(&mut stand.heard().marks);
        assert!(told.contains(&Mark { id: AchievementId::FirstVictory, now: 1, target: 1 }), "{told:?}");
        assert!(told.contains(&Mark { id: AchievementId::MonsterBane, now: 400, target: 1000 }), "{told:?}");

        app.update();
        app.world_mut().resource_mut::<PlayerProfile>().stats.kills = 450;
        app.update();
        app.update();
        let told = std::mem::take(&mut stand.heard().marks);
        assert_eq!(
            told,
            [
                Mark { id: AchievementId::MonsterBane, now: 450, target: 1000 },
                Mark { id: AchievementId::LegionBreaker, now: 450, target: 10_000 },
            ]
        );
        // Progress erased in the game takes nothing back there.
        app.world_mut().resource_mut::<PlayerProfile>().stats.kills = 0;
        app.update();
        assert!(stand.heard().marks.is_empty());

        ask(&mut app, AccountAsk::Show);
        assert_eq!(stand.heard().shown, 1);
    }

    #[test]
    fn a_linked_player_is_signed_in_at_the_next_start_and_what_was_offline_is_told() {
        let stand = Stand::default();
        let mut profile = seasoned();
        profile.settings.game_account = true;
        let mut app = app(&stand, profile);
        assert_eq!(stand.heard().sign_ins, [false], "without a screen of its own");
        assert_eq!(standing(&app), Standing::Failed, "no connection");
        assert!(linked(&app), "and still wanted");
        assert!(stand.heard().marks.is_empty());
        // Back in the camp it is tried again.
        for screen in [GameState::Records, GameState::MainMenu] {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
        }
        assert_eq!(stand.heard().sign_ins, [false, false]);
        stand.heard().signed_in = SignIn::In;
        app.update();
        assert!(!stand.heard().marks.is_empty());
    }

    #[test]
    fn unlinked_it_hears_no_more() {
        let stand = Stand::default();
        stand.heard().signed_in = SignIn::In;
        let mut app = app(&stand, seasoned());
        ask(&mut app, AccountAsk::Link);
        assert_eq!(standing(&app), Standing::Linked);
        ask(&mut app, AccountAsk::Unlink);
        stand.heard().marks.clear();
        app.world_mut().resource_mut::<PlayerProfile>().stats.kills = 900;
        app.update();
        app.update();
        assert!(stand.heard().marks.is_empty());
        assert_eq!((standing(&app), linked(&app)), (Standing::NotLinked, false));
    }

    #[test]
    fn a_computer_has_no_service_to_offer() {
        let mut app = crate::headless_gameplay();
        app.init_resource::<PlayerProfile>().add_plugins(GameAccountPlugin);
        app.update();
        assert_eq!(*app.world().resource::<GameAccount>(), GameAccount::default());
    }
}
