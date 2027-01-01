//! The day's ranking (`emberbound_domain::ranking`), as the app asks the server
//! for it: when the player opens its screen, joins, takes another name or
//! leaves ([`RankingAsk`]), and as a run ends, for who joined. The server is
//! the play stats' (`tools/stats-worker`, `/v1/daily`), so a build without an
//! address for those has no ranking either.
//!
//! The day after, at the main menu or the next of those, it also asks what
//! place a day that is over ended in. What that pays waits in the profile until
//! the player takes it, on the camp's card or the ranking's screen (`ui`).
//!
//! Nobody's result is sent before they join. One request is on its way at a
//! time, and what was asked meanwhile goes after it, so that a result can't
//! arrive behind the word to take it off. One that is not answered is let go,
//! and what it was to say stays in the profile to go with the next. Presentation
//! only: nothing here reaches a run.

use std::time::Duration;

use bevy::asset::uuid::Uuid;
use bevy::prelude::*;
use emberbound_core::{CatchingUp, GameState, PlayerProfile, Ranking, RankingAsk, Today, Tuning};
use emberbound_domain::ranking::{Request, Standings, league};

use crate::analytics::STATS_URL;

/// How long an answer may take.
const PATIENCE: Duration = Duration::from_secs(12);
/// When the device itself stops a request, so that none that was given up
/// reaches the server behind a later one. `MainActivity.RANKING_PATIENCE` is
/// Android's.
#[cfg(any(target_arch = "wasm32", target_os = "ios"))]
const STOPPED_AFTER: Duration = Duration::from_secs(10);

pub struct RankingPlugin;

impl Plugin for RankingPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<RankingLine>()
            && let Some(line) = line()
        {
            app.insert_resource(RankingLine(line));
        }
        app.init_resource::<Ranking>()
            .init_resource::<OnItsWay>()
            .add_message::<RankingAsk>()
            .add_systems(OnEnter(GameState::MainMenu), catch_up)
            .add_systems(OnEnter(GameState::GameOver), catch_up)
            .add_systems(OnEnter(GameState::Victory), catch_up)
            .add_systems(
                Update,
                (take_asks, hear)
                    .chain()
                    .after(crate::daily::turn_day)
                    .run_if(not(emberbound_core::catching_up)),
            );
    }
}

/// The way to the server. Each `post` takes the place of the one before.
pub trait Line: Send + Sync {
    fn post(&mut self, body: String);
    /// The answer to the last `post`, once: its text, or `Err` if there is none
    /// to be had.
    fn answer(&mut self) -> Option<Result<String, ()>>;
}

#[derive(Resource)]
pub struct RankingLine(pub Box<dyn Line>);

/// What was asked last and not answered yet, and when it is given up.
#[derive(Resource, Default)]
struct OnItsWay {
    request: Option<(Request, Duration)>,
    /// There is more to say after it.
    again: bool,
    /// The player wants to see how the day stands. Without that nothing is
    /// asked but to send a result or to take one off.
    look: bool,
    /// The server did not take the last result: see how the day stands without.
    refused: bool,
}

/// What the server says to a result of a day that is over or not yet begun by
/// its clock.
const NOT_TODAY: &str = "not today";

/// The ranking's address at the stats receiver's, if the build has one.
#[cfg_attr(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")), allow(dead_code))]
fn ranking_url(stats: &str) -> Option<String> {
    let base = crate::analytics::stats_url(stats)?.strip_suffix("/v1/batch")?;
    Some(format!("{base}/v1/daily"))
}

/// A roll of dice nobody can guess.
fn roll() -> u64 {
    let (high, low) = Uuid::new_v4().as_u64_pair();
    // Six bits of it are always the same, but not in the same places.
    high.rotate_left(32) ^ low
}

/// Sends what waits to be sent: a run's result, or what an earlier try did not
/// bring over.
fn catch_up(resuming: Option<Res<CatchingUp>>, mut asks: MessageWriter<RankingAsk>) {
    if resuming.is_none() {
        asks.write(RankingAsk::CatchUp);
    }
}

fn take_asks(
    mut asks: MessageReader<RankingAsk>,
    time: Res<Time<Real>>,
    today: Res<Today>,
    tuning: Res<Tuning>,
    mut profile: ResMut<PlayerProfile>,
    mut ranking: ResMut<Ranking>,
    mut line: Option<ResMut<RankingLine>>,
    mut on_its_way: ResMut<OnItsWay>,
) {
    if on_its_way.request.is_none() && !on_its_way.again && asks.is_empty() {
        return;
    }
    let league = league(&profile, tuning.realms.objectives_to_unlock);
    if profile.bypass_change_detection().ranking.turn(today.day, today.seconds_left) {
        profile.set_changed();
    }
    for &ask in asks.read() {
        if ask == RankingAsk::CatchUp && !profile.ranking.waits(today.day, today.seconds_left, league) {
            continue;
        }
        on_its_way.again = true;
        on_its_way.look |= ask != RankingAsk::CatchUp;
        let record = &mut profile.ranking;
        // So that the screen can say what joining would show.
        record.named(roll());
        match ask {
            RankingAsk::Look | RankingAsk::CatchUp => {}
            RankingAsk::Join => record.join(),
            RankingAsk::Rename => record.rename(roll()),
            RankingAsk::Leave => record.leave(),
        }
    }
    if on_its_way.request.is_some() || !std::mem::take(&mut on_its_way.again) {
        return;
    }
    let Some(line) = line.as_mut() else {
        ranking.unreachable = true;
        return;
    };
    let request = if std::mem::take(&mut on_its_way.refused) {
        profile.ranking.look(today.day, league)
    } else {
        profile.ranking.ask(today.day, today.seconds_left, league, roll)
    };
    if !on_its_way.look && matches!(request, Request::Look { .. }) {
        ranking.asking = false;
        return;
    }
    line.0.post(request.to_json());
    on_its_way.request = Some((request, time.elapsed() + PATIENCE));
    (ranking.asking, ranking.unreachable) = (true, false);
}

fn hear(
    time: Res<Time<Real>>,
    today: Res<Today>,
    tuning: Res<Tuning>,
    mut profile: ResMut<PlayerProfile>,
    mut ranking: ResMut<Ranking>,
    line: Option<ResMut<RankingLine>>,
    mut on_its_way: ResMut<OnItsWay>,
) {
    let Some(mut line) = line else { return };
    let Some((request, until)) = on_its_way.request.as_ref() else { return };
    let text = match line.0.answer() {
        Some(text) => text.ok(),
        None if time.elapsed() >= *until => None,
        None => return,
    };
    let look = matches!(request, Request::Look { .. });
    let refused =
        matches!(request, Request::Send { .. }) && text.as_ref().is_some_and(|text| text.trim() == NOT_TODAY);
    // One about another day or league answers something else.
    let answer = text
        .and_then(|text| Standings::read(&text))
        .filter(|told| (told.day, told.league) == request.about())
        .inspect(|told| profile.ranking.answered(request, told, &tuning.ranking.prizes));
    let of_today = request.about().0 == today.day;
    on_its_way.request = None;
    if answer.is_some() {
        on_its_way.look &= !of_today;
        let league = league(&profile, tuning.realms.objectives_to_unlock);
        // What still waits behind a look was refused just before, or is asked
        // for since.
        let more = if look {
            on_its_way.again
        } else {
            profile.ranking.waits(today.day, today.seconds_left, league)
        };
        on_its_way.again = on_its_way.look || more;
    } else if refused {
        (on_its_way.again, on_its_way.refused) = (on_its_way.look, on_its_way.look);
    } else {
        info!("The day's ranking did not answer");
        on_its_way.look &= on_its_way.again;
    }
    *ranking = Ranking {
        unreachable: answer.is_none() && !refused,
        standings: answer.filter(|_| of_today).or_else(|| ranking.standings.take()),
        asking: on_its_way.again,
    };
}

/// This device's way to the server; none on a computer's own build.
fn line() -> Option<Box<dyn Line>> {
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    return ranking_url(STATS_URL).map(|url| Box::new(device::DeviceLine::new(url)) as Box<dyn Line>);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        let _ = STATS_URL;
        None
    }
}

/// The browser's own fetch. The body is plain text, so no cookie or extra
/// header goes with it.
#[cfg(target_arch = "wasm32")]
mod device {
    use std::sync::{Arc, Mutex};

    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::{JsFuture, spawn_local};
    use web_sys::{AbortSignal, RequestCredentials, RequestInit, Response};

    use super::STOPPED_AFTER;

    type Slot = Arc<Mutex<Option<Result<String, ()>>>>;

    pub struct DeviceLine {
        url: String,
        slot: Slot,
    }

    impl DeviceLine {
        pub fn new(url: String) -> Self {
            Self { url, slot: Slot::default() }
        }
    }

    impl super::Line for DeviceLine {
        fn post(&mut self, body: String) {
            // A late answer to the one before goes to a slot nobody reads.
            self.slot = Slot::default();
            let (url, slot) = (self.url.clone(), self.slot.clone());
            spawn_local(async move {
                let answer = fetch(&url, &body).await.map_err(|_| ());
                *slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(answer);
            });
        }

        fn answer(&mut self) -> Option<Result<String, ()>> {
            self.slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()
        }
    }

    async fn fetch(url: &str, body: &str) -> Result<String, JsValue> {
        let window = web_sys::window().ok_or(JsValue::NULL)?;
        let options = RequestInit::new();
        options.set_method("POST");
        options.set_credentials(RequestCredentials::Omit);
        options.set_body(&JsValue::from_str(body));
        // Browsers from before 2022 don't have it, and would stop the game.
        let signals = js_sys::Reflect::get(&window, &"AbortSignal".into())?;
        if js_sys::Reflect::has(&signals, &"timeout".into())? {
            options.set_signal(Some(&AbortSignal::timeout_with_u32(STOPPED_AFTER.as_millis() as u32)));
        }
        let response: Response =
            JsFuture::from(window.fetch_with_str_and_init(url, &options)).await?.dyn_into()?;
        // A refusal is a text too, which is no ranking.
        JsFuture::from(response.text()?).await?.as_string().ok_or(JsValue::NULL)
    }
}

/// Through the phone's own system, off the game's threads, like the play stats:
/// nothing goes with it that tells the phone or its owner.
#[cfg(target_os = "android")]
mod device {
    use emberbound_core::activity;

    pub struct DeviceLine {
        url: String,
    }

    impl DeviceLine {
        pub fn new(url: String) -> Self {
            Self { url }
        }
    }

    impl super::Line for DeviceLine {
        fn post(&mut self, body: String) {
            activity::send("askRanking", &format!("{}\n{body}", self.url));
        }

        /// The activity gives an empty text for no answer.
        fn answer(&mut self) -> Option<Result<String, ()>> {
            activity::take("rankingAnswer").map(|text| if text.is_empty() { Err(()) } else { Ok(text) })
        }
    }
}

#[cfg(target_os = "ios")]
mod device {
    use std::sync::{Arc, Mutex};

    use block2::RcBlock;
    use objc2_foundation::{
        NSData, NSError, NSMutableURLRequest, NSString, NSURL, NSURLResponse, NSURLSession,
    };

    type Slot = Arc<Mutex<Option<Result<String, ()>>>>;

    pub struct DeviceLine {
        url: String,
        slot: Slot,
    }

    impl DeviceLine {
        pub fn new(url: String) -> Self {
            Self { url, slot: Slot::default() }
        }
    }

    impl super::Line for DeviceLine {
        fn post(&mut self, body: String) {
            // A late answer to the one before goes to a slot nobody reads.
            self.slot = Slot::default();
            let Some(address) = NSURL::URLWithString(&NSString::from_str(&self.url)) else {
                *self.slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Err(()));
                return;
            };
            let request = NSMutableURLRequest::requestWithURL(&address);
            request.setHTTPMethod(&NSString::from_str("POST"));
            request.setTimeoutInterval(super::STOPPED_AFTER.as_secs_f64());
            for (header, value) in [("Content-Type", "text/plain;charset=UTF-8"), ("User-Agent", "Alaz")] {
                request.setValue_forHTTPHeaderField(
                    Some(&NSString::from_str(value)),
                    &NSString::from_str(header),
                );
            }
            request.setHTTPBody(Some(&NSData::with_bytes(body.as_bytes())));
            let slot = self.slot.clone();
            let done = RcBlock::new(move |data: *mut NSData, _: *mut NSURLResponse, error: *mut NSError| {
                // SAFETY: the session hands over an object or null, its own for the call.
                let data = unsafe { data.as_ref() }.filter(|_| error.is_null());
                // A refusal is a text too, which is no ranking.
                let answer = data.and_then(|data| String::from_utf8(data.to_vec()).ok()).ok_or(());
                *slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(answer);
            });
            // SAFETY: the block only keeps what may go to another thread.
            unsafe { NSURLSession::sharedSession().dataTaskWithRequest_completionHandler(&request, &done) }
                .resume();
        }

        fn answer(&mut self) -> Option<Result<String, ()>> {
            self.slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use emberbound_core::CommandQueue;
    use emberbound_domain::command::Command;
    use emberbound_domain::ranking::Score;

    use super::*;

    /// A server that keeps what it was asked and answers as told.
    #[derive(Clone, Default)]
    struct Server(Arc<Mutex<(Vec<String>, Option<Result<String, ()>>)>>);

    impl Line for Server {
        fn post(&mut self, body: String) {
            self.0.lock().unwrap().0.push(body);
        }

        fn answer(&mut self) -> Option<Result<String, ()>> {
            self.0.lock().unwrap().1.take()
        }
    }

    impl Server {
        fn asked(&self) -> Vec<String> {
            std::mem::take(&mut self.0.lock().unwrap().0)
        }

        /// The one request since the last look, answered as it should be.
        fn answers(&self, app: &mut App) -> String {
            let asked = self.asked();
            assert_eq!(asked.len(), 1, "{asked:?}");
            self.says(Ok(&empty(&asked[0])));
            app.update();
            asked.into_iter().next().unwrap()
        }

        fn says(&self, answer: Result<&str, ()>) {
            self.0.lock().unwrap().1 = Some(answer.map(str::to_owned));
        }
    }

    /// An empty ranking, as the one just asked for.
    fn empty(request: &str) -> String {
        let of = |field: &str| {
            let after = request.split_once(&format!("\"{field}\":")).unwrap().1;
            after.chars().take_while(char::is_ascii_digit).collect::<String>()
        };
        format!("day {}\nleague {}\nplayers 0\n", of("day"), of("league"))
    }

    fn app(server: &Server) -> App {
        let mut app = crate::headless_gameplay();
        app.insert_resource(RankingLine(Box::new(server.clone()))).add_plugins(RankingPlugin);
        app.update();
        app
    }

    fn ask(app: &mut App, ask: RankingAsk) {
        app.world_mut().write_message(ask);
        app.update();
    }

    fn ranking(app: &App) -> &Ranking {
        app.world().resource::<Ranking>()
    }

    /// A short run, struck down.
    fn play_a_run(app: &mut App) {
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(5) });
        for _ in 0..40 {
            app.update();
        }
        app.world_mut().resource_mut::<emberbound_core::RunStats>().kills += 30;
        for _ in 0..600 {
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.extend([Command::Hurt { amount: 100_000.0 }, Command::GiveUp]);
            app.update();
            if *app.world().resource::<State<GameState>>().get() == GameState::GameOver {
                app.update();
                return;
            }
        }
        panic!("the run never ended");
    }

    fn best(app: &App) -> Option<Score> {
        app.world().resource::<PlayerProfile>().ranking.best_on(app.world().resource::<Today>().day)
    }

    fn joined(server: &Server) -> App {
        let mut app = app(server);
        play_a_run(&mut app);
        ask(&mut app, RankingAsk::Join);
        app
    }

    fn record(app: &mut App) -> Mut<'_, emberbound_domain::ranking::RankRecord> {
        app.world_mut().resource_mut::<PlayerProfile>().map_unchanged(|profile| &mut profile.ranking)
    }

    fn is(request: &str, kind: &str) -> bool {
        request.contains(&format!("\"ask\":\"{kind}\""))
    }

    #[test]
    fn a_run_sends_nothing_of_who_did_not_join() {
        let server = Server::default();
        let mut app = app(&server);
        play_a_run(&mut app);
        assert!(best(&app).is_some());
        assert!(server.asked().is_empty(), "nobody asked to be in it");
        ask(&mut app, RankingAsk::Look);
        let asked = server.answers(&mut app);
        assert!(is(&asked, "look"), "{asked}");
        assert!(!asked.contains("points") && !asked.contains("key") && !asked.contains("name"));
    }

    #[test]
    fn who_joins_has_their_best_sent_at_once_and_after_better_runs() {
        let server = Server::default();
        let mut app = joined(&server);
        assert!(ranking(&app).asking);
        let asked = server.answers(&mut app);
        assert!(is(&asked, "send") && asked.contains(r#""points":"#), "{asked}");
        assert!(!ranking(&app).asking && ranking(&app).standings.is_some());
        ask(&mut app, RankingAsk::Look);
        assert!(is(&server.answers(&mut app), "look"), "the server has it");
        // A worse run is not sent, a better one is.
        record(&mut app).best.as_mut().unwrap().points = 50_000;
        play_a_run(&mut app);
        assert!(server.asked().is_empty());
        record(&mut app).best.as_mut().unwrap().points = 1;
        play_a_run(&mut app);
        assert!(is(&server.answers(&mut app), "send"));
        assert!(server.asked().is_empty());
    }

    #[test]
    fn no_answer_says_so_and_the_result_goes_with_the_next_ask() {
        let server = Server::default();
        let mut app = joined(&server);
        for refusal in [Err(()), Ok("not found"), Ok("day 1\nleague 9\nplayers 1\n")] {
            assert!(is(&server.asked()[0], "send"), "still to send");
            server.says(refusal);
            app.update();
            assert!(ranking(&app).unreachable && !ranking(&app).asking);
            assert!(ranking(&app).standings.is_none());
            // The end of any run tries again, as does the main menu.
            ask(&mut app, RankingAsk::CatchUp);
        }
        server.answers(&mut app);
        assert!(!ranking(&app).unreachable);
        ask(&mut app, RankingAsk::CatchUp);
        assert!(server.asked().is_empty(), "nothing is left to say");
        // Kept on the screen through a bad moment of the network.
        ask(&mut app, RankingAsk::Look);
        server.says(Err(()));
        app.update();
        assert!(ranking(&app).unreachable && ranking(&app).standings.is_some());
    }

    #[test]
    fn leaving_waits_for_what_is_on_its_way_and_is_said_until_it_is_heard() {
        let server = Server::default();
        let mut app = joined(&server);
        ask(&mut app, RankingAsk::Leave);
        assert!(!record(&mut app).joined, "at once, on the screen");
        assert!(is(&server.answers(&mut app), "send"), "the word to go does not pass it");
        app.update();
        assert!(is(&server.asked()[0], "leave"));
        server.says(Err(()));
        app.update();
        ask(&mut app, RankingAsk::CatchUp);
        assert!(is(&server.answers(&mut app), "leave"));
        app.update();
        assert!(server.asked().is_empty());
        ask(&mut app, RankingAsk::Look);
        assert!(!server.answers(&mut app).contains("key"));
    }

    #[test]
    fn nothing_but_what_waits_is_said_with_the_screen_shut() {
        let server = Server::default();
        let mut app = joined(&server);
        server.answers(&mut app);
        // They left without a connection, and closed the screen.
        ask(&mut app, RankingAsk::Leave);
        server.asked();
        server.says(Err(()));
        app.update();
        ask(&mut app, RankingAsk::CatchUp);
        assert!(is(&server.answers(&mut app), "leave"));
        app.update();
        app.update();
        assert!(server.asked().is_empty() && !ranking(&app).asking);
    }

    #[test]
    fn a_result_the_servers_clock_refuses_does_not_hide_the_day() {
        let server = Server::default();
        let mut app = joined(&server);
        assert!(is(&server.asked()[0], "send"));
        server.says(Ok(NOT_TODAY));
        app.update();
        app.update();
        assert!(is(&server.answers(&mut app), "look"));
        assert!(!ranking(&app).unreachable && ranking(&app).standings.is_some());
        app.update();
        assert!(server.asked().is_empty(), "it does not go round and round");
        ask(&mut app, RankingAsk::Look);
        assert!(is(&server.asked()[0], "send"), "the clock may be right by now");
    }

    #[test]
    fn a_run_that_ended_past_midnight_is_sent_and_then_the_new_day_shown() {
        let server = Server::default();
        let mut app = app(&server);
        play_a_run(&mut app);
        // Five minutes into the day after.
        let today = 366;
        *app.world_mut().resource_mut::<Today>() = Today { day: today, seconds_left: 86_100, ..default() };
        record(&mut app).day = Some(today - 1);
        ask(&mut app, RankingAsk::Join);
        let first = server.answers(&mut app);
        assert!(is(&first, "send") && first.contains(&format!("\"day\":{},", today - 1)), "{first}");
        assert!(ranking(&app).standings.is_none(), "yesterday's is not today's");
        app.update();
        let then = server.answers(&mut app);
        assert!(is(&then, "look") && then.contains(&format!("\"day\":{today},")), "{then}");
        assert!(ranking(&app).standings.is_some());
    }

    /// Who was in yesterday's ranking, at noon of the day after, and the server's
    /// answer about it.
    fn day_after(server: &Server) -> (App, String) {
        let mut app = joined(server);
        server.answers(&mut app);
        let before = app.world().resource::<Today>().day;
        *app.world_mut().resource_mut::<Today>() =
            Today { day: before + 1, seconds_left: 43_200, ..default() };
        let league = record(&mut app).sent.unwrap();
        let name = record(&mut app).name.unwrap().to_text();
        let told = format!("day {before}\nleague {league}\nplayers 9\nyou 2 {name} 90 emberwood 60\n");
        (app, told)
    }

    #[test]
    fn the_day_after_the_main_menu_asks_for_the_place_once_and_nothing_else() {
        let server = Server::default();
        let (mut app, told) = day_after(&server);
        ask(&mut app, RankingAsk::CatchUp);
        let asked = server.asked();
        assert!(is(&asked[0], "look") && asked[0].contains("key"), "{asked:?}");
        // No answer: asked again the next time.
        server.says(Err(()));
        app.update();
        assert!(record(&mut app).prize().is_none());
        ask(&mut app, RankingAsk::CatchUp);
        assert_eq!(server.asked(), asked);
        server.says(Ok(&told));
        app.update();
        let prize = record(&mut app).prize().unwrap();
        assert_eq!((prize.rank, prize.players), (2, 9));
        ask(&mut app, RankingAsk::CatchUp);
        app.update();
        assert!(server.asked().is_empty() && !ranking(&app).asking);
    }

    #[test]
    fn the_screen_shows_today_after_yesterdays_place() {
        let server = Server::default();
        let (mut app, told) = day_after(&server);
        ask(&mut app, RankingAsk::Look);
        server.asked();
        server.says(Ok(&told));
        app.update();
        assert!(record(&mut app).prize().is_some() && ranking(&app).asking);
        app.update();
        let today = app.world().resource::<Today>().day;
        let then = server.answers(&mut app);
        assert!(then.contains(&format!("\"day\":{today},")) && !then.contains("key"), "{then}");
        assert!(ranking(&app).standings.as_ref().is_some_and(|told| told.day == today));
        app.update();
        assert!(server.asked().is_empty());
    }

    #[test]
    fn who_leaves_while_the_place_is_asked_for_is_taken_off() {
        let server = Server::default();
        let (mut app, told) = day_after(&server);
        ask(&mut app, RankingAsk::CatchUp);
        server.asked();
        ask(&mut app, RankingAsk::Leave);
        server.says(Ok(&told));
        app.update();
        app.update();
        assert!(is(&server.asked()[0], "leave"));
        assert!(record(&mut app).prize().is_none());
    }

    #[test]
    fn a_build_without_a_server_says_it_cant_be_reached() {
        let mut app = crate::headless_gameplay();
        app.add_plugins(RankingPlugin);
        app.update();
        ask(&mut app, RankingAsk::Look);
        assert!(ranking(&app).unreachable && !ranking(&app).asking);
        assert!(app.world().resource::<PlayerProfile>().ranking.name.is_some());
    }

    #[test]
    fn the_address_is_the_stats_receivers() {
        assert_eq!(ranking_url(""), None);
        assert_eq!(ranking_url("https://alaz-stats.example.workers.dev/else"), None);
        assert_eq!(
            ranking_url("https://alaz-stats.example.workers.dev/v1/batch"),
            Some("https://alaz-stats.example.workers.dev/v1/daily".to_owned())
        );
    }

    #[test]
    fn rolls_differ() {
        let rolls: std::collections::BTreeSet<u64> = (0..1_000).map(|_| roll()).collect();
        assert_eq!(rolls.len(), 1_000);
    }
}
