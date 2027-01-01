//! The day's ranking (`emberbound_domain::ranking`), as the app asks the server
//! for it: when the player opens its screen, joins, takes another name or
//! leaves ([`RankingAsk`]), and as a run ends, for who joined. The server is
//! the play stats' (`tools/stats-worker`, `/v1/daily`), so a build without an
//! address for those has no ranking either.
//!
//! Nobody's result is sent before they join. One request is on its way at a
//! time; one that is not answered is let go, and the result stays in the
//! profile to go with the next. Presentation only: nothing here reaches a run.

use std::time::Duration;

use bevy::asset::uuid::Uuid;
use bevy::prelude::*;
use emberbound_core::{CatchingUp, GameState, PlayerProfile, Ranking, RankingAsk, Today, Tuning};
use emberbound_domain::ranking::{Request, Standings, league};

use crate::analytics::STATS_URL;

/// How long an answer may take.
const PATIENCE: Duration = Duration::from_secs(12);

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
            .add_systems(OnEnter(GameState::GameOver), send_best)
            .add_systems(OnEnter(GameState::Victory), send_best)
            .add_systems(Update, (take_asks, hear).chain().run_if(not(emberbound_core::catching_up)));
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
struct OnItsWay(Option<(Request, Duration)>);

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

fn send_best(
    today: Res<Today>,
    profile: Res<PlayerProfile>,
    resuming: Option<Res<CatchingUp>>,
    mut asks: MessageWriter<RankingAsk>,
) {
    if resuming.is_none() && profile.ranking.joined && today.score.is_some_and(|(_, best)| best) {
        asks.write(RankingAsk::Look);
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
    let Some(&ask) = asks.read().last() else { return };
    let league = league(&profile, tuning.realms.objectives_to_unlock);
    let record = &mut profile.ranking;
    // So that the screen can say what joining would show.
    record.named(roll());
    let mut request = None;
    match ask {
        RankingAsk::Look => {}
        RankingAsk::Join => record.join(),
        RankingAsk::Rename => record.rename(roll()),
        RankingAsk::Leave => request = record.leave(today.day, league),
    }
    let request = request.unwrap_or_else(|| record.ask(today.day, league, roll));
    let Some(line) = line.as_mut() else {
        ranking.unreachable = true;
        return;
    };
    line.0.post(request.to_json());
    on_its_way.0 = Some((request, time.elapsed() + PATIENCE));
    (ranking.asking, ranking.unreachable) = (true, false);
}

fn hear(
    time: Res<Time<Real>>,
    mut profile: ResMut<PlayerProfile>,
    mut ranking: ResMut<Ranking>,
    line: Option<ResMut<RankingLine>>,
    mut on_its_way: ResMut<OnItsWay>,
) {
    let Some(mut line) = line else { return };
    let Some((request, until)) = on_its_way.0.as_ref() else { return };
    let answer = match line.0.answer() {
        Some(answer) => answer.ok().and_then(|text| Standings::read(&text)),
        None if time.elapsed() >= *until => None,
        None => return,
    };
    if answer.is_some() {
        profile.ranking.answered(request);
    } else {
        info!("The day's ranking did not answer");
    }
    *ranking = Ranking {
        unreachable: answer.is_none(),
        standings: answer.or_else(|| ranking.standings.take()),
        asking: false,
    };
    on_its_way.0 = None;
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
    use web_sys::{RequestCredentials, RequestInit, Response};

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
        let response: Response =
            JsFuture::from(window.fetch_with_str_and_init(url, &options)).await?.dyn_into()?;
        if !response.ok() {
            return Err(JsValue::NULL);
        }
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
                // A refusal is a text too, which the ranking can't read.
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

        fn says(&self, answer: Result<&str, ()>) {
            self.0.lock().unwrap().1 = Some(answer.map(str::to_owned));
        }
    }

    const ANSWER: &str = "day 0\nleague 1\nplayers 0\n";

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

    #[test]
    fn a_run_sends_nothing_of_who_did_not_join() {
        let server = Server::default();
        let mut app = app(&server);
        play_a_run(&mut app);
        assert!(best(&app).is_some());
        assert!(server.asked().is_empty(), "nobody asked to be in it");
        ask(&mut app, RankingAsk::Look);
        let asked = server.asked();
        assert!(asked.len() == 1 && asked[0].contains(r#""ask":"look""#), "{asked:?}");
        assert!(!asked[0].contains("points") && !asked[0].contains("key") && !asked[0].contains("name"));
    }

    #[test]
    fn who_joins_has_their_best_sent_at_once_and_after_better_runs() {
        let server = Server::default();
        let mut app = app(&server);
        play_a_run(&mut app);
        ask(&mut app, RankingAsk::Join);
        let asked = server.asked();
        assert!(asked[0].contains(r#""ask":"send""#) && asked[0].contains(r#""points":"#), "{asked:?}");
        assert!(ranking(&app).asking);
        server.says(Ok(ANSWER));
        app.update();
        assert!(!ranking(&app).asking && ranking(&app).standings.is_some());
        ask(&mut app, RankingAsk::Look);
        assert!(server.asked()[0].contains(r#""ask":"look""#), "the server has it");
        // A worse run is not sent, a better one is.
        app.world_mut().resource_mut::<PlayerProfile>().ranking.best.as_mut().unwrap().points = 50_000;
        play_a_run(&mut app);
        assert!(server.asked().is_empty());
        app.world_mut().resource_mut::<PlayerProfile>().ranking.best.as_mut().unwrap().points = 1;
        play_a_run(&mut app);
        assert!(server.asked()[0].contains(r#""ask":"send""#));
        ask(&mut app, RankingAsk::Leave);
        assert!(server.asked()[0].contains(r#""ask":"leave""#));
        assert!(!app.world().resource::<PlayerProfile>().ranking.joined);
    }

    #[test]
    fn no_answer_says_so_and_the_result_goes_with_the_next_ask() {
        let server = Server::default();
        let mut app = app(&server);
        play_a_run(&mut app);
        for refusal in [Err(()), Ok("not found"), Ok("<html>log in</html>")] {
            ask(&mut app, RankingAsk::Join);
            server.says(refusal);
            app.update();
            assert!(ranking(&app).unreachable && !ranking(&app).asking);
            assert!(server.asked()[0].contains(r#""ask":"send""#), "still to send");
        }
        server.says(Ok(ANSWER));
        ask(&mut app, RankingAsk::Look);
        assert!(!ranking(&app).unreachable);
        // Kept on the screen through a bad moment of the network.
        ask(&mut app, RankingAsk::Look);
        server.says(Err(()));
        app.update();
        assert!(ranking(&app).unreachable && ranking(&app).standings.is_some());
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
