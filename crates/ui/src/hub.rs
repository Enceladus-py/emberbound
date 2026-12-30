//! The Hearth camp (#424), where the game opens: a clearing in the woods,
//! drawn as a run's world is ([`stage`]), with the fire in the middle, the
//! people of the camp round it at their work, and the hero walking among them
//! with the stick or the keys, their dragon trotting behind. Near someone, a
//! speech bubble with their name shows over them and the Talk button, a wooden
//! token under the right thumb (the left with left-handed controls), lights up;
//! Talk (or E, or Enter) has them greet the hero with one of their lines, and
//! a second Talk opens their screen: the Smith the Forge, the Quartermaster
//! the equipment, the Alchemist the potions, the Tailor the Shop, the
//! Chronicler the records, the Dragon keeper the dragons, and the realm gate
//! the hero screen, where a run begins; the spark bowl leads to the ember vale
//! (`crate::vale`) while its embers are gathered. The daily board shows the day's
//! missions on a card, which a second Talk closes. On touch, tapping someone walks the
//! hero over and starts the talk. Leaving any of those screens returns here,
//! the hero still standing where they talked, and what was picked there shows:
//! the hero and their weapon and clothes, the dragon, the gear on the
//! Quartermaster's table, the potions by the cauldron, the Forge's glow.
//!
//! Who and what stands where is `assets/data/hub.ron`
//! (`emberbound_domain::hub`), the path out of the camp to the cliff and its
//! torches too (#447); what each opens is [`opens`]. The wallet sits
//! top right, Settings top left, with the guide and, once a run is behind the
//! player, a button that sets out again with the last loadout (#710). The Simple menu
//! setting shows the old grid menu (`crate::main_menu`) instead. Menus only:
//! nothing here runs in a run.

mod credits;
pub(crate) mod guide;
mod herd;
mod scene;
pub(crate) mod stage;

use bevy::prelude::*;
use emberbound_core::{
    CanSendStats, ChangeScreen, CommandQueue, FxRng, GameCue, GameState, Language, MainCamera, PlayerProfile,
    RunSetup, SpriteId, SpriteLibrary, Today, Tuning, VIEW_HEIGHT, ViewAngle,
};
use emberbound_domain::daily::status_line;
use emberbound_domain::guide::Topic;
use emberbound_domain::hub::{HubTable, NpcId, PlaceId};
use emberbound_domain::lexicon::{Key, Lang, upper};
use emberbound_domain::missions::Mission;
use emberbound_domain::ports::RandomSource;
use emberbound_pixelart::{TalkFace, UiIcon, talk_frame};

use self::guide::{CampGuide, GuidePage, Mark};
use crate::dragons::DragonsReturn;
use crate::menu::{MenuItem, MenuPressed};
use crate::potions::PotionsReturn;
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, device_label, hint_backing, label, say, say_with, set_text, text_shadow, ui_icon,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<CampHero>()
        .init_resource::<DragonsReturn>()
        .add_plugins((stage::plugin, credits::plugin, herd::plugin, guide::plugin))
        // Before the stage is set: it stands the hero where this says.
        .add_systems(OnEnter(GameState::Hearth), spawn_camp.in_set(RunSetup::Reset))
        .add_systems(
            Update,
            (choose, walk, place, turn_card, show_bubble, turn_token, name_place)
                .chain()
                .run_if(in_state(GameState::Hearth)),
        )
        .add_systems(
            Update,
            lift_veil.run_if(
                in_state(GameState::Hearth)
                    .or_else(in_state(GameState::Undercity))
                    .or_else(in_state(GameState::EmberVale)),
            ),
        )
        // After the menus have moved the focus for the frame.
        .add_systems(PostUpdate, keep_talk_focused.run_if(in_state(GameState::Hearth)));
}

/// How large someone's tap target is, in camp units about their feet, and at
/// least how large in pixels; and the gate's.
const TARGET: Vec2 = Vec2::new(24.0, 26.0);
const TARGET_LEAST: f32 = 56.0;
const GATE_TARGET: Vec2 = Vec2::new(44.0, 50.0);
/// The speech bubble's width, how far over someone's feet it floats (camp
/// units), and how near the screen's edges it may come.
const BUBBLE_WIDTH: f32 = 280.0;
const BUBBLE_OVER: f32 = 24.0;
const BUBBLE_MARGIN: f32 = 12.0;
/// How long the camp stays covered as it opens, in frames: it is raised anew
/// each time, which takes a phone a long frame, and its figures show a frame
/// after that. Then how many seconds the cover takes to lift, and the longest
/// step it takes in one frame, so a slow frame never skips the fade.
const VEIL_FRAMES: u8 = 3;
const VEIL_SECONDS: f32 = 0.22;
const VEIL_STEP: f32 = 0.034;
/// The Talk button: how many times its art's size, about 60 pixels on a small
/// phone; how far it is from the bottom; and how many seconds it stays sunk
/// after a press, however short.
const TALK_SCALE: f32 = 3.0;
const TALK_BOTTOM: f32 = 40.0;
const TALK_SUNK: f32 = 0.14;
/// How far in from the right the Talk button sits, as a share of a wide
/// phone's screen: under a resting thumb, between the Tailor and the
/// Chronicler. On a squarer screen the Tailor stands there, so it moves out
/// towards the corner, down to this many pixels. With left-handed controls
/// the right thumb walks, so all of this is mirrored to the left.
const TALK_INSET: f32 = 0.14;
const TALK_CORNER: f32 = 24.0;
/// The screens' width over height from which it is all the way out, and in.
const TALK_SHAPES: (f32, f32) = (1.6, 2.0);

/// Where the hero stands in the camp, who they are walking to, and who is
/// talking to them. Kept between visits, so Back returns beside whoever
/// opened the screen.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct CampHero {
    /// Camp units from the fire; `None` until the camp is first entered.
    at: Option<(f32, f32)>,
    /// Tapped to walk to, and the way there round what is between.
    target: Option<Goal>,
    way: Option<(f32, f32)>,
    /// Greeted by, and with which line.
    talking: Option<(NpcId, u8)>,
    /// The path's torches lit so far, a bit each: they stay lit behind the
    /// hero until the camp opens anew with them back in it.
    torches: u32,
    /// The place they were last in, whose name was shown.
    place: Option<PlaceId>,
}

/// Who or where a tap sends the hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Goal {
    Npc(NpcId),
    Place(PlaceId),
}

impl CampHero {
    /// Walks the hero over to `npc`, who greets them, as a tap on them does.
    pub fn visit(&mut self, npc: NpcId) {
        self.head_for(Some(Goal::Npc(npc)));
    }

    /// Who is near enough to talk to.
    fn near(&self, hub: &HubTable, runs: u32) -> Option<NpcId> {
        self.at.and_then(|at| hub.in_reach(at, runs))
    }

    /// Whether they are where the last tap sent them.
    pub fn arrived(&self) -> bool {
        self.target.is_none()
    }

    /// Walks the hero over to `place`, as a tap on its signpost does.
    pub fn go(&mut self, place: PlaceId) {
        self.head_for(Some(Goal::Place(place)));
    }

    /// Walks the hero a step of `length` camp units towards `to`, as the
    /// stick does; whether they are there.
    pub fn stroll(&mut self, hub: &HubTable, to: (f32, f32), length: f32) -> bool {
        let at = Vec2::from(self.at.unwrap_or(hub.start));
        let way = Vec2::from(to) - at;
        self.head_for(None);
        self.at = Some(hub.walk(at.into(), way.clamp_length_max(length).into()));
        way.length() <= length
    }

    /// Sets out for `goal`, or stops, forgetting the way of any walk before.
    fn head_for(&mut self, goal: Option<Goal>) {
        self.target = goal;
        self.way = None;
    }
}

/// What a button in the camp does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    /// Someone of the camp: tapped, the hero walks over and talks.
    Npc(NpcId),
    /// A signpost, by its place in the table: tapped, the hero walks where it
    /// leads.
    Sign(usize),
    Talk,
    Settings,
    /// Starts a run with the last loadout (#710).
    Again,
    /// Opens the newcomers' guide ([`guide`]).
    Guide,
}

#[derive(Component)]
struct Bubble;
#[derive(Component)]
struct BubbleText;
/// The name under someone's feet.
#[derive(Component)]
struct NameOf(NpcId);
#[derive(Component)]
struct TalkCaption;
/// The line at the bottom that says how to walk and talk.
#[derive(Component)]
struct WalkHint;
/// The Talk button's token: whether a finger or the mouse holds it down, and
/// how many seconds more it stays sunk.
#[derive(Component, Default)]
struct TalkToken {
    held: bool,
    sunk: f32,
}

/// Holds the Talk button's token down, or lets it up.
fn hold(tokens: &mut Query<&mut TalkToken>, held: bool) {
    for mut token in tokens {
        token.held = held;
    }
}
/// The night over the camp as it opens, the same as behind every menu, so
/// leaving one the camp fades in instead of popping up piece by piece.
#[derive(Component)]
pub(crate) struct Veil {
    /// Frames still to stay whole for, then the share of the fade left.
    frames: u8,
    left: f32,
}

/// Covers `screen` while it is raised.
pub(crate) fn veil(screen: GameState) -> impl Bundle {
    (
        DespawnOnExit(screen),
        Veil { frames: VEIL_FRAMES, left: 1.0 },
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        GlobalZIndex(theme::z::BANNER),
        // Taps go through to what is under it.
        Pickable::IGNORE,
    )
}

/// The day's missions, shown while the hero reads the board.
#[derive(Component)]
struct DailyCard(Vec<Mission>);

/// The screen talking to `npc` opens; none for the daily board, which shows
/// the day's missions where it stands.
pub(crate) fn opens(npc: NpcId) -> Option<GameState> {
    Some(match npc {
        NpcId::Smith => GameState::Forge,
        NpcId::Quartermaster => GameState::Equipment,
        NpcId::Alchemist => GameState::Potions,
        NpcId::Tailor => GameState::Shop,
        NpcId::Chronicler => GameState::Records,
        NpcId::Storyteller => GameState::Scrolls,
        NpcId::Undercity => GameState::Undercity,
        NpcId::DragonKeeper => GameState::Dragons,
        NpcId::RealmGate => GameState::Heroes,
        NpcId::SparkBowl => GameState::EmberVale,
        NpcId::NoticeBoard => return None,
    })
}

/// How far up `npc`'s tap target the mark of someone new floats, in percent:
/// over a person's head, but low in the gate's arch, whose top is off the
/// screen from where the hero starts.
fn mark_height(npc: NpcId) -> f32 {
    if npc == NpcId::RealmGate { 14.0 } else { 64.0 }
}

/// How large `npc`'s tap target is, in camp units.
fn target(npc: NpcId) -> Vec2 {
    if npc == NpcId::RealmGate { GATE_TARGET } else { TARGET }
}

/// Where the camp shows on the screen, in the UI's own pixels.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lens {
    /// The camp point in the middle of the screen, and the screen's size.
    middle: Vec2,
    pub(crate) screen: Vec2,
    /// Pixels to a camp unit.
    pub(crate) scale: f32,
}

impl Lens {
    /// The camera's view of a place whose own units `units` turns the world into.
    pub(crate) fn of(
        window: &Window,
        scale: f32,
        (transform, projection): (&Transform, &Projection),
        units: fn(Vec2) -> Vec2,
    ) -> Option<Self> {
        let screen = window.size() / scale;
        let height = match projection {
            Projection::Orthographic(ortho) if ortho.area.height() > 0.0 => ortho.area.height(),
            _ => VIEW_HEIGHT,
        };
        (screen.min_element() > 0.0).then(|| Lens {
            middle: units(transform.translation.truncate()),
            screen,
            scale: screen.y / height,
        })
    }

    /// Where camp point `at` shows, from the top left.
    pub(crate) fn show(&self, at: Vec2) -> Vec2 {
        self.screen * 0.5 + (at - self.middle) * self.scale * Vec2::new(1.0, -1.0)
    }
}

fn spawn_camp(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    daily: Res<Today>,
    mut hero: ResMut<CampHero>,
    mut guide: ResMut<CampGuide>,
    can_send: Option<Res<CanSendStats>>,
) {
    let lang = language.0;
    let hub = &tuning.hub;
    // The first time here they hear the story.
    let story = (!profile.guide.story).then_some(GuidePage::Story(0));
    guide.show(story.or_else(|| guide::question(&profile, can_send.is_some())));
    if hero.at.is_none() {
        hero.at = Some(hub.start);
    }
    if hero.at.is_some_and(|at| hub.along_trail(at) == 0.0) {
        hero.torches = 0;
    }
    hero.head_for(None);
    // A screen visited is a talk ended: back here, they greet anew.
    hero.talking = None;
    let runs = profile.camp_runs();
    commands.spawn(veil(GameState::Hearth));
    commands
        .spawn((
            DespawnOnExit(GameState::Hearth),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            // The camp shows through, and takes no taps of its own.
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            for spec in hub.shown(runs) {
                let mut npc_item = root.spawn((
                    Item::Npc(spec.npc),
                    MenuItem { order: 10 + spec.npc as u32, adjustable: false },
                    Node {
                        position_type: PositionType::Absolute,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ));
                let mut ring = None;
                npc_item.with_children(|npc| {
                    // Its focus shows on a ring of its own, so the figure
                    // keeps no box round it.
                    ring = Some(npc.spawn((Node::default(), Pickable::IGNORE)).id());
                    npc.spawn(guide::mark(Mark::Npc(spec.npc), mark_height(spec.npc)));
                    // Their name under their feet, on one line.
                    npc.spawn((
                        NameOf(spec.npc),
                        Node {
                            position_type: PositionType::Absolute,
                            top: percent(100),
                            width: px(200),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![(
                            label(say(lang, Key::NpcName(spec.npc)), font::SMALL, theme::PARCHMENT),
                            text_shadow(font::SMALL),
                        )],
                    ));
                });
                if let Some(ring) = ring {
                    npc_item.insert(crate::menu::FocusRing(ring));
                }
            }
            let signs = hub.signs.iter().enumerate().filter(|(_, sign)| hub.sign_shown(sign, runs));
            for (index, sign) in signs {
                let mut sign_item = root.spawn((
                    Item::Sign(index),
                    MenuItem { order: 40 + index as u32, adjustable: false },
                    Node {
                        position_type: PositionType::Absolute,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ));
                let mut ring = None;
                sign_item.with_children(|post| {
                    // As people have, so no box hides the post.
                    ring = Some(post.spawn((Node::default(), Pickable::IGNORE)).id());
                    if sign.to != PlaceId::Hearth {
                        post.spawn(guide::mark(Mark::Place(sign.to), 100.0));
                    }
                    // Where it leads, under its foot, as people's names are.
                    post.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: percent(100),
                            width: px(200),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![(
                            label(say(lang, Key::PlaceName(sign.to)), font::SMALL, theme::XP),
                            text_shadow(font::SMALL),
                        )],
                    ));
                });
                if let Some(ring) = ring {
                    sign_item.insert(crate::menu::FocusRing(ring));
                }
            }
            // The name of a place, as the hero walks in.
            root.spawn((
                PlaceTitle { shown: f32::INFINITY },
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(TITLE_DOWN),
                    left: px(0),
                    right: px(0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(label("", font::TITLE, theme::XP), text_shadow(font::TITLE))],
            ));
            // The speech bubble, over whoever is in reach.
            root.spawn((
                Bubble,
                Pickable::IGNORE,
                Visibility::Hidden,
                crate::widgets::panel(Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(px(12), px(6)),
                    width: px(BUBBLE_WIDTH),
                    justify_content: JustifyContent::Center,
                    ..default()
                }),
                children![(
                    BubbleText,
                    label("", font::SMALL, theme::PARCHMENT),
                    TextLayout::justify(Justify::Center)
                )],
            ));
            // Talk, at the bottom under the thumb that does not walk: a token
            // with its word below.
            let mut token = None;
            let left_handed = profile.settings.left_handed;
            let (left, right) = at_side(left_handed, TALK_CORNER);
            let mut talk = root.spawn((
                Item::Talk,
                credits::Chrome,
                MenuItem { order: 0, adjustable: false },
                Node {
                    position_type: PositionType::Absolute,
                    // Where [`place`] puts it on the screen's shape.
                    left,
                    right,
                    bottom: px(TALK_BOTTOM),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(2),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
            talk.with_children(|talk| {
                token = Some(talk.spawn((TalkToken::default(), talk_token(&library))).id());
                talk.spawn((
                    TalkCaption,
                    label(say(lang, Key::HubTalk), font::BODY, theme::MUTED),
                    text_shadow(font::BODY),
                ));
            });
            if let Some(token) = token {
                // It always has the focus, so it keeps no frame for it.
                talk.insert(crate::menu::FocusRing(token));
            }
            talk.observe(|_: On<PointerPress>, mut tokens: Query<&mut TalkToken>| hold(&mut tokens, true))
                .observe(|_: On<PointerRelease>, mut tokens: Query<&mut TalkToken>| hold(&mut tokens, false))
                .observe(|_: On<PointerOut>, mut tokens: Query<&mut TalkToken>| hold(&mut tokens, false))
                .observe(|_: On<PointerCancel>, mut tokens: Query<&mut TalkToken>| hold(&mut tokens, false));
            root.spawn(daily_card(&library, &profile, &daily, lang));
            // Settings, top left; the wallet top right.
            root.spawn((
                credits::Chrome,
                crate::notch::Edge::Left(20.0),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(20),
                    top: px(16),
                    column_gap: px(10),
                    ..default()
                },
            ))
            .with_children(|corner| {
                corner.spawn(pill(
                    Item::Settings,
                    1,
                    ui_icon(&library, UiIcon::Settings, 2.0, theme::PARCHMENT),
                    label(say(lang, Key::MenuSettings), font::SMALL, theme::PARCHMENT),
                ));
                corner.spawn(pill(
                    Item::Guide,
                    2,
                    ui_icon(&library, UiIcon::Star, 2.0, theme::XP),
                    label(guide::caption(lang), font::SMALL, theme::PARCHMENT),
                ));
                // Past the first run the loadout is one they played.
                if profile.stats.runs > 0 {
                    corner.spawn(pill(
                        Item::Again,
                        3,
                        ui_icon(&library, UiIcon::Play, 2.0, theme::EMBER),
                        device_label(Key::SetOutAgainKey, Key::SetOutAgain, font::SMALL, theme::PARCHMENT),
                    ));
                }
            });
            root.spawn((
                credits::Chrome,
                crate::notch::Edge::Right(24.0),
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                )],
            ));
            // The hint stands in the middle: in the corner it lay over the
            // undercity's name (#637).
            root.spawn((
                WalkHint,
                credits::Chrome,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(14),
                    left: px(0),
                    right: px(0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    label("", font::SMALL, theme::PARCHMENT),
                    text_shadow(font::SMALL),
                    hint_backing(),
                    DeviceText { keyboard: Key::HubHintKeys, touch: Some(Key::HubHintTouch) },
                )],
            ));
        });
}

/// The Talk button's token, nobody near yet.
fn talk_token(library: &SpriteLibrary) -> impl Bundle + use<> {
    let size = library.size(SpriteId::TalkButton) * TALK_SCALE;
    (
        ImageNode::from_atlas_image(
            library.image(SpriteId::TalkButton),
            TextureAtlas {
                layout: library.layout(SpriteId::TalkButton),
                index: talk_frame(TalkFace::Quiet, false),
            },
        ),
        Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() },
        Pickable::IGNORE,
    )
}

/// Lights the Talk button's token near someone, shows the way in once they
/// talk, and sinks it while it is pressed.
fn turn_token(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: Res<CampHero>,
    profile: Res<PlayerProfile>,
    (keys, mouse, touches): (
        Option<Res<ButtonInput<KeyCode>>>,
        Option<Res<ButtonInput<MouseButton>>>,
        Option<Res<Touches>>,
    ),
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    mut tokens: Query<(&mut TalkToken, &mut ImageNode)>,
) {
    // A touch that comes and goes within one slow frame never sends its
    // release, so the token also comes up once nothing is down.
    let down = mouse.is_some_and(|mouse| mouse.get_pressed().next().is_some())
        || touches.is_some_and(|touches| touches.iter().next().is_some());
    let tapped = pressed.read().any(|press| matches!(items.get(press.item), Ok(Item::Talk)))
        || keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyE));
    let near = hero.near(&tuning.hub, profile.camp_runs());
    let face = match (near, hero.talking) {
        (Some(npc), Some((talking, _))) if talking == npc => TalkFace::Open,
        (Some(_), _) => TalkFace::Near,
        (None, _) => TalkFace::Quiet,
    };
    for (mut token, mut image) in &mut tokens {
        if token.held && !down {
            token.held = false;
        }
        let sunk = if tapped || token.held { TALK_SUNK } else { (token.sunk - time.delta_secs()).max(0.0) };
        if token.sunk != sunk {
            token.sunk = sunk;
        }
        let frame = talk_frame(face, sunk > 0.0);
        if image.texture_atlas.as_ref().is_some_and(|atlas| atlas.index != frame)
            && let Some(atlas) = image.texture_atlas.as_mut()
        {
            atlas.index = frame;
        }
    }
}

/// Fades the night off the camp once it stands, then takes it away.
fn lift_veil(
    time: Res<Time>,
    mut commands: Commands,
    mut veils: Query<(Entity, &mut Veil, &mut BackgroundColor)>,
) {
    for (entity, mut veil, mut color) in &mut veils {
        if veil.frames > 0 {
            veil.frames -= 1;
            continue;
        }
        veil.left -= time.delta_secs().min(VEIL_STEP) / VEIL_SECONDS;
        if veil.left <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            color.0 = theme::NIGHT.with_alpha(veil.left);
        }
    }
}

/// The day's missions, how they stand and that every run counts.
/// [`show_bubble`] shows it while the hero reads the board.
fn daily_card(
    library: &SpriteLibrary,
    profile: &PlayerProfile,
    today: &Today,
    lang: Lang,
) -> impl Bundle + use<> {
    let line = |words: String, color: Color| (label(words, font::SMALL, color), text_shadow(font::SMALL));
    let status = status_line(lang, &profile.daily, today.day, today.seconds_left);
    (
        DailyCard(profile.daily.missions.clone()),
        Visibility::Hidden,
        Pickable::IGNORE,
        crate::notch::Edge::Left(24.0),
        crate::widgets::panel(Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(96),
            width: px(480),
            padding: UiRect::axes(px(18), px(14)),
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            ..default()
        }),
        children![
            (label(say(lang, Key::MenuDaily), font::BODY, theme::EMBER), text_shadow(font::BODY)),
            line(upper(lang, &status), theme::XP),
            crate::missions::rows(&profile.daily.missions, lang, library),
            line(say(lang, Key::DailyHint), theme::MUTED),
        ],
    )
}

/// A small button in a corner: an icon and a caption.
fn pill(item: Item, order: u32, icon: impl Bundle, caption: impl Bundle) -> impl Bundle {
    (
        item,
        MenuItem { order, adjustable: false },
        Node {
            min_height: px(48),
            padding: UiRect::axes(px(12), px(6)),
            border: px(2).all(),
            border_radius: BorderRadius::MAX,
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![icon, caption],
    )
}

/// Keeps the keyboard's focus on Talk: the walk keys are the menus' keys
/// too, and must not move it to Settings or a far NPC, so Enter talks. A page
/// of the guide open over the camp keeps its own.
fn keep_talk_focused(
    items: Query<(Entity, &Item)>,
    guide: Res<CampGuide>,
    focus: Option<ResMut<crate::menu::MenuFocus>>,
) {
    let Some(mut focus) = focus.filter(|_| guide.open.is_none()) else { return };
    let talk = items.iter().find(|(_, item)| **item == Item::Talk).map(|(entity, _)| entity);
    if talk.is_some() && focus.0 != talk {
        focus.0 = talk;
    }
}

/// What a press of Talk (or E, or a tap on whoever is in reach) does: the
/// first greets, the second opens their screen.
#[allow(clippy::too_many_arguments)]
fn talk(
    hero: &mut CampHero,
    near: Option<NpcId>,
    hub: &HubTable,
    rng: &mut FxRng,
    screens: &mut MessageWriter<ChangeScreen>,
    cues: &mut MessageWriter<GameCue>,
    (potions_return, dragons_return): (&mut PotionsReturn, &mut DragonsReturn),
    met: (&PlayerProfile, &mut CampGuide),
    bowl_rests: bool,
) {
    let Some(npc) = near else { return };
    match hero.talking {
        // Its bubble says for how long.
        Some((NpcId::SparkBowl, _)) if npc == NpcId::SparkBowl && bowl_rests => {
            cues.write(GameCue::UiTap);
        }
        Some((talking, _)) if talking == npc => {
            // These two are also steps of other screens: say where back is.
            match npc {
                NpcId::Alchemist => potions_return.0 = GameState::Hearth,
                NpcId::DragonKeeper => dragons_return.0 = Some(GameState::Hearth),
                _ => {}
            }
            match opens(npc) {
                Some(screen) => _ = screens.write(ChangeScreen(screen)),
                // The board, read.
                None => {
                    hero.talking = None;
                    cues.write(GameCue::UiTap);
                }
            }
        }
        _ => greet(hero, npc, hub, rng, cues, met),
    }
}

/// `npc` greets the hero with one of their lines, or, the first time, says
/// who they are.
fn greet(
    hero: &mut CampHero,
    npc: NpcId,
    hub: &HubTable,
    rng: &mut FxRng,
    cues: &mut MessageWriter<GameCue>,
    (profile, guide): (&PlayerProfile, &mut CampGuide),
) {
    let lines = hub.spec(npc).map_or(1, |spec| spec.greetings).max(1);
    // Cosmetic: which line never changes anything else.
    hero.talking = Some((npc, rng.index(usize::from(lines)) as u8));
    cues.write(voice(npc));
    if !profile.guide.knows(npc) {
        guide.show(Some(GuidePage::Meet(npc)));
    }
}

/// `npc` speaking, in their own voice.
fn voice(npc: NpcId) -> GameCue {
    match npc {
        // Paper has no voice.
        NpcId::NoticeBoard => GameCue::UiTap,
        // The gate and the stairs hum low; the people from the Smith's
        // rumble up.
        NpcId::RealmGate | NpcId::Undercity | NpcId::SparkBowl => GameCue::Talk { voice: 0 },
        NpcId::Storyteller => GameCue::Talk { voice: 7 },
        _ => GameCue::Talk { voice: npc as u8 + 1 },
    }
}

/// R, but not with Control or Command: in a browser that asks for a reload.
fn sets_out_by(keys: &ButtonInput<KeyCode>) -> bool {
    use KeyCode::{ControlLeft, ControlRight, KeyR, SuperLeft, SuperRight};
    keys.just_pressed(KeyR) && !keys.any_pressed([ControlLeft, ControlRight, SuperLeft, SuperRight])
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut hero: ResMut<CampHero>,
    mut rng: ResMut<FxRng>,
    mut screens: MessageWriter<ChangeScreen>,
    mut potions_return: ResMut<PotionsReturn>,
    mut dragons_return: ResMut<DragonsReturn>,
    mut cues: MessageWriter<GameCue>,
    mut guide: ResMut<CampGuide>,
    clock: Res<Today>,
) {
    if guide.holds() {
        // The open page has the presses.
        pressed.clear();
        return;
    }
    let hub = &tuning.hub;
    let near = hero.near(hub, profile.camp_runs());
    let mut wants_talk = keys.as_ref().is_some_and(|keys| keys.just_pressed(KeyCode::KeyE));
    let mut sets_out = profile.stats.runs > 0 && keys.is_some_and(|keys| sets_out_by(&keys));
    for press in pressed.read() {
        match items.get(press.item) {
            Ok(Item::Talk) => wants_talk = true,
            Ok(&Item::Npc(npc)) if near == Some(npc) => wants_talk = true,
            Ok(&Item::Npc(npc)) => hero.visit(npc),
            Ok(&Item::Sign(index)) => {
                if let Some(sign) = hub.signs.get(index) {
                    hero.go(sign.to);
                }
            }
            Ok(Item::Guide) => guide.show(Some(GuidePage::Topic(Topic::Camp))),
            Ok(Item::Again) => sets_out = true,
            Ok(Item::Settings) => _ = screens.write(ChangeScreen(GameState::Settings)),
            Err(_) => {}
        }
    }
    if sets_out {
        // The gate's hum, and off.
        cues.write(voice(NpcId::RealmGate));
        screens.write(ChangeScreen(GameState::InRun));
        return;
    }
    if wants_talk {
        let returns = (&mut *potions_return, &mut *dragons_return);
        talk(
            &mut hero,
            near,
            hub,
            &mut rng,
            &mut screens,
            &mut cues,
            returns,
            (&profile, &mut guide),
            profile.flights.ready_in(clock.now, &tuning.bond.flight) > 0,
        );
    }
}

/// Which way the stick or the keys push, on the screen.
pub(crate) fn pushed(queue: &CommandQueue) -> Vec2 {
    // The input adapter turned the stick onto the slanted ground; camp units
    // are the screen's, so turn it back.
    let ground = Vec2::from(queue.live().movement);
    if ground == Vec2::ZERO {
        ground
    } else {
        ViewAngle::get().to_screen(ground).normalize_or_zero() * ground.length().min(1.0)
    }
}

/// Walks the hero: by the stick or the keys, or towards whoever was tapped
/// (then greets them on arrival). Walking off ends a talk.
fn walk(
    time: Res<Time>,
    queue: Res<CommandQueue>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut hero: ResMut<CampHero>,
    mut rng: ResMut<FxRng>,
    mut cues: MessageWriter<GameCue>,
    mut guide: ResMut<CampGuide>,
) {
    if guide.holds() {
        return;
    }
    let hub = &tuning.hub;
    let Some(at) = hero.at else { return };
    let dt = time.delta_secs().min(0.1);
    let movement = pushed(&queue);
    let next = if movement != Vec2::ZERO {
        hero.head_for(None);
        Some(hub.walk(at, (movement.x * hub.speed * dt, movement.y * hub.speed * dt)))
    } else if let Some(target) = hero.target {
        let step = match target {
            Goal::Npc(npc) => hub.step_towards(at, npc, dt, &mut hero.way),
            Goal::Place(place) => hub.arrival(place).and_then(|to| hub.step_to(at, to, dt, &mut hero.way)),
        };
        match step {
            Some(next) => Some(next),
            None => {
                // Arrived: whoever is there greets the hero.
                hero.head_for(None);
                if let Goal::Npc(target) = target
                    && hero.talking.is_none_or(|(npc, _)| npc != target)
                {
                    greet(&mut hero, target, hub, &mut rng, &mut cues, (&profile, &mut guide));
                }
                None
            }
        }
    } else {
        None
    };
    if let Some(next) = next {
        hero.at = Some(next);
    }
    let near = hero.near(hub, profile.camp_runs());
    if hero.talking.is_some_and(|(npc, _)| Some(npc) != near) {
        hero.talking = None;
    }
}

/// The name of the place the hero walked into, and for how long it has shown.
#[derive(Component, Debug)]
struct PlaceTitle {
    shown: f32,
}
/// How far down the screen it stands, how long it stays and how long it takes
/// to fade in and out.
const TITLE_DOWN: f32 = 96.0;
const TITLE_SECONDS: f32 = 2.4;
const TITLE_FADE: f32 = 0.4;

/// Names each place as the hero comes into it, but not the one the camp
/// opens in.
fn name_place(
    time: Res<Time>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut hero: ResMut<CampHero>,
    mut titles: Query<(&mut PlaceTitle, &mut Visibility, &Children)>,
    mut words: Query<(&mut Text, &mut TextColor)>,
) {
    let here = hero.at.and_then(|at| tuning.hub.place_at(at));
    let came = here.is_some() && here != hero.place;
    let first = hero.place.is_none();
    if came {
        hero.place = here;
    }
    for (mut title, mut visibility, children) in &mut titles {
        title.shown += time.delta_secs();
        if came && !first {
            title.shown = 0.0;
        }
        let shown = title.shown < TITLE_SECONDS;
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        if !shown {
            continue;
        }
        let fade = (title.shown / TITLE_FADE).min((TITLE_SECONDS - title.shown) / TITLE_FADE).clamp(0.0, 1.0);
        for &child in children {
            let Ok((mut text, mut color)) = words.get_mut(child) else { continue };
            if let Some(place) = here.filter(|_| came) {
                text.0 = upper(language.0, &say(language.0, Key::PlaceName(place)));
            }
            color.0 = theme::XP.with_alpha(fade);
        }
    }
}

/// Keeps everyone's tap target on them, and the bubble over whoever is in
/// reach, as the camera moves.
fn place(
    tuning: Res<Tuning>,
    hero: Res<CampHero>,
    profile: Res<PlayerProfile>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    mut items: Query<(&Item, &mut Node), Without<Bubble>>,
    mut bubble: Query<&mut Node, With<Bubble>>,
) {
    let (Ok(window), Ok(camera)) = (window.single(), camera.single()) else { return };
    let Some(lens) = Lens::of(window, ui_scale.map_or(1.0, |scale| scale.0), camera, stage::to_camp) else {
        return;
    };
    let hub = &tuning.hub;
    for (item, mut node) in &mut items {
        if *item == Item::Talk {
            let sides = at_side(profile.settings.left_handed, talk_inset(lens.screen));
            if (node.left, node.right) != sides {
                (node.left, node.right) = sides;
            }
        }
        let (size, foot) = match *item {
            Item::Npc(npc) => (target(npc), hub.spec(npc).map(|spec| spec.at)),
            Item::Sign(index) => (TARGET, hub.signs.get(index).map(|sign| sign.at)),
            Item::Talk | Item::Settings | Item::Again | Item::Guide => continue,
        };
        let Some(foot) = foot else { continue };
        let size = (size * lens.scale).max(Vec2::splat(TARGET_LEAST));
        let feet = lens.show(foot.into());
        put(&mut node, feet - Vec2::new(size.x * 0.5, size.y));
        if node.width != px(size.x) {
            node.width = px(size.x);
            node.height = px(size.y);
        }
    }
    let near = hero.near(hub, profile.camp_runs());
    if let (Some(spec), Ok(mut node)) = (near.and_then(|npc| hub.spec(npc)), bubble.single_mut()) {
        let over = if spec.npc == NpcId::RealmGate { GATE_TARGET.y } else { BUBBLE_OVER };
        let head = lens.show(Vec2::from(spec.at) + Vec2::Y * over);
        // Its foot on their head, the whole of it on the screen.
        let left = (head.x - BUBBLE_WIDTH * 0.5)
            .min(lens.screen.x - BUBBLE_WIDTH - BUBBLE_MARGIN)
            .max(BUBBLE_MARGIN);
        let bottom = (lens.screen.y - head.y).min(lens.screen.y - 130.0);
        if (node.left, node.bottom) != (px(left), px(bottom)) {
            node.left = px(left);
            node.bottom = px(bottom);
        }
    }
}

/// The `left` and `right` of a node `inset` pixels in from the left or the
/// right of the screen.
fn at_side(left: bool, inset: f32) -> (Val, Val) {
    if left { (px(inset), Val::Auto) } else { (Val::Auto, px(inset)) }
}

/// How far from its side the Talk button is on a `screen` of this size.
fn talk_inset(screen: Vec2) -> f32 {
    let (square, wide) = TALK_SHAPES;
    let share = ((screen.x / screen.y - square) / (wide - square)).clamp(0.0, 1.0);
    TALK_CORNER.lerp(screen.x * TALK_INSET, share)
}

pub(crate) fn put(node: &mut Mut<Node>, at: Vec2) {
    if (node.left, node.top) != (px(at.x), px(at.y)) {
        node.left = px(at.x);
        node.top = px(at.y);
    }
}

/// Posts the card anew when the missions change: the day's first look, or a new
/// day.
fn turn_card(
    mut commands: Commands,
    cards: Query<(Entity, &DailyCard, &ChildOf)>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    daily: Res<Today>,
    language: Res<Language>,
) {
    for (card, posted, root) in &cards {
        if posted.0 != profile.daily.missions {
            commands.entity(card).despawn();
            commands.entity(root.0).with_child(daily_card(&library, &profile, &daily, language.0));
        }
    }
}

/// The bubble over whoever is in reach: their name, or their greeting once
/// they talk; and the Talk button's caption.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn show_bubble(
    tuning: Res<Tuning>,
    clock: Res<Today>,
    hero: Res<CampHero>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut bubble: Query<&mut Visibility, (With<Bubble>, Without<NameOf>)>,
    mut card: Query<&mut Visibility, (With<DailyCard>, Without<Bubble>, Without<NameOf>)>,
    mut names: Query<(&NameOf, &Children, &mut Visibility)>,
    boxes: Query<(&ComputedNode, &UiGlobalTransform)>,
    talk: Query<(Entity, &Item)>,
    mut texts: Query<(&mut Text, &mut TextColor, Has<BubbleText>), Or<(With<BubbleText>, With<TalkCaption>)>>,
) {
    let hub = &tuning.hub;
    let lang: Lang = language.0;
    let near = hero.near(hub, profile.camp_runs());
    for mut visibility in &mut bubble {
        let shown = if near.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(shown);
    }
    let reading =
        near == Some(NpcId::NoticeBoard) && hero.talking.is_some_and(|(npc, _)| npc == NpcId::NoticeBoard);
    for mut visibility in &mut card {
        visibility.set_if_neq(if reading { Visibility::Inherited } else { Visibility::Hidden });
    }
    // Not the one the hero stands on, which the bubble has, nor any that
    // slid under the Talk button, across its caption.
    let area = |of: Entity| {
        let (node, place) = boxes.get(of).ok()?;
        Some(Rect::from_center_size(place.translation, node.size))
    };
    let button = talk.iter().find(|(_, item)| **item == Item::Talk).and_then(|(talk, _)| area(talk));
    for (&NameOf(npc), words, mut visibility) in &mut names {
        let covered = button.is_some_and(|button| {
            words.iter().filter_map(area).any(|words| !button.intersect(words).is_empty())
        });
        let hidden = near == Some(npc) || covered;
        visibility.set_if_neq(if hidden { Visibility::Hidden } else { Visibility::Inherited });
    }
    let rests = profile.flights.ready_in(clock.now, &tuning.bond.flight);
    let at_bowl =
        near == Some(NpcId::SparkBowl) && hero.talking.is_some_and(|(npc, _)| npc == NpcId::SparkBowl);
    for (mut text, mut color, is_bubble) in &mut texts {
        let (words, tint) = match (near, hero.talking, is_bubble) {
            // The spark bowl tells when the next flight is, or what it adds to a streak.
            (_, _, true) if at_bowl && rests > 0 => (crate::vale::rests(rests, lang), theme::PARCHMENT),
            (_, _, true) if at_bowl && profile.flights.streak_at(clock.now, &tuning.bond.flight) > 0 => {
                let streak = profile.flights.streak_at(clock.now, &tuning.bond.flight).saturating_add(1);
                let bonus = tuning.bond.flight.streak_bonus(streak);
                (say_with(lang, Key::FlightStreak, &[&streak, &bonus]), theme::PARCHMENT)
            }
            (_, _, false) if at_bowl && rests > 0 => (say(lang, Key::HubTalk), theme::MUTED),
            (_, _, false) if at_bowl => (say(lang, Key::FlightGo), theme::XP),
            (Some(npc), Some((talking, line)), true) if talking == npc => {
                (say(lang, Key::NpcGreeting(npc, line)), theme::PARCHMENT)
            }
            (Some(npc), _, true) => (say(lang, Key::NpcName(npc)), theme::EMBER),
            (Some(npc), Some((talking, _)), false) if talking == npc => {
                (say(lang, if reading { Key::Back } else { Key::HubOpen }), theme::XP)
            }
            (Some(_), _, false) => (say(lang, Key::HubTalk), theme::EMBER),
            (None, _, true) => (String::new(), theme::PARCHMENT),
            (None, _, false) => (say(lang, Key::HubTalk), theme::MUTED),
        };
        set_text(&mut text, words);
        color.set_if_neq(TextColor(tint));
    }
}

#[cfg(test)]
pub(super) mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    /// The camp of someone who knows everyone in it.
    pub(super) fn app() -> App {
        camp(emberbound_domain::guide::Guide::known())
    }

    /// The camp as a new player finds it.
    pub(super) fn newcomer() -> App {
        camp(default())
    }

    fn camp(guide: emberbound_domain::guide::Guide) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_message::<MenuPressed>()
            .init_resource::<PotionsReturn>()
            .add_plugins((crate::hearth::plugin, plugin));
        app.world_mut().resource_mut::<PlayerProfile>().guide = guide;
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Hearth);
        app.update();
        app
    }

    pub(super) fn press(app: &mut App, wanted: Item) {
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let item = items.iter(app.world()).find(|(_, item)| **item == wanted).map(|(entity, _)| entity);
        app.world_mut().write_message(MenuPressed { item: item.unwrap(), step: 1 });
        app.update();
    }

    pub(super) fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    /// A name that slid under the Talk button makes way for its caption, and
    /// comes back once clear of it.
    #[test]
    fn no_name_shows_through_under_the_talk_button() {
        let mut app = app();
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let talk = items.iter(app.world()).find(|(_, item)| **item == Item::Talk).unwrap().0;
        let mut names = app.world_mut().query::<(Entity, &NameOf, &Children)>();
        let (name, words) = names
            .iter(app.world())
            .find(|(_, of, _)| of.0 == NpcId::Chronicler)
            .map(|(name, _, words)| (name, words[0]))
            .unwrap();
        let stand = |app: &mut App, at: Vec2| {
            for (entity, at, size) in
                [(talk, Vec2::ZERO, Vec2::splat(100.0)), (words, at, Vec2::new(80.0, 10.0))]
            {
                app.world_mut()
                    .entity_mut(entity)
                    .insert((ComputedNode { size, ..default() }, UiGlobalTransform::from_translation(at)));
            }
            app.update();
            *app.world().get::<Visibility>(name).unwrap()
        };
        assert_eq!(stand(&mut app, Vec2::new(60.0, 40.0)), Visibility::Hidden);
        assert_eq!(stand(&mut app, Vec2::new(95.0, 40.0)), Visibility::Inherited, "beside it");
        assert_eq!(stand(&mut app, Vec2::new(0.0, 60.0)), Visibility::Inherited, "below it");
    }

    /// The Talk button lights up near someone, sinks under a press and shows
    /// the way in once they talk.
    #[test]
    fn the_talk_button_shows_what_a_press_does() {
        let mut app = app();
        let frame = |app: &mut App| {
            let mut tokens = app.world_mut().query_filtered::<&ImageNode, With<TalkToken>>();
            tokens.single(app.world()).unwrap().texture_atlas.as_ref().unwrap().index
        };
        assert_eq!(frame(&mut app), talk_frame(TalkFace::Quiet, false));
        stand_by(&mut app, NpcId::Smith);
        app.update();
        assert_eq!(frame(&mut app), talk_frame(TalkFace::Near, false));
        press(&mut app, Item::Talk);
        assert_eq!(frame(&mut app), talk_frame(TalkFace::Open, true), "sunk");
        app.world_mut().query::<&mut TalkToken>().single_mut(app.world_mut()).unwrap().sunk = 0.0;
        app.update();
        assert_eq!(frame(&mut app), talk_frame(TalkFace::Open, false));
        // A press resting on it keeps it down, and it comes up once nothing
        // is down, even if no release was sent.
        app.init_resource::<ButtonInput<MouseButton>>();
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.world_mut().query::<&mut TalkToken>().single_mut(app.world_mut()).unwrap().held = true;
        app.update();
        assert_eq!(frame(&mut app), talk_frame(TalkFace::Open, true), "held");
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        app.update();
        assert!(!app.world_mut().query::<&TalkToken>().single(app.world()).unwrap().held, "let go");
    }

    /// From the start of the camp the Talk button hides nobody and no sign, and
    /// takes no one's taps, on any shape of screen and for either hand; on a
    /// wide phone it is well in from the corner.
    #[test]
    fn the_talk_button_stands_clear_of_everyone_round_the_fire() {
        // The token and its caption, and a name under someone's feet.
        let (button, name) = (Vec2::new(120.0, 124.0), 24.0);
        let hub = HubTable::shipped();
        let people = hub.npcs.iter().map(|spec| (Vec2::from(spec.at), target(spec.npc)));
        let signs = hub.signs.iter().map(|sign| (Vec2::from(sign.at), TARGET));
        let round_the_fire: Vec<_> = people
            .chain(signs)
            .filter(|(at, _)| hub.place_at((*at).into()) == Some(PlaceId::Hearth))
            .collect();
        assert!(round_the_fire.len() >= 8);
        for (width, height) in
            [(1024.0, 768.0), (1180.0, 820.0), (1280.0, 800.0), (1280.0, 720.0), (2400.0, 1080.0)]
        {
            let screen = Vec2::new(width, height) * (720.0 / height);
            // As tall as `world`'s camera shows the turned view.
            let reach = emberbound_core::ViewAngle::get().corner_reach(Vec2::new(width / height, 1.0));
            let scale = screen.y / (444.0 / reach).clamp(140.0, 200.0);
            let lens = Lens { middle: stage::aim(&hub, hub.start.into()), screen, scale };
            let top = screen.y - TALK_BOTTOM - button.y;
            let left = screen.x - talk_inset(screen) - button.x;
            for &(at, size) in &round_the_fire {
                let feet = lens.show(at);
                let half = size.x * scale * 0.5;
                let above = feet.y + name <= top;
                let clear = above || feet.x + half <= left || feet.x - half >= left + button.x;
                // Mirrored for left-handed controls.
                let (from, to) = (screen.x - left - button.x, screen.x - left);
                let mirrored = above || feet.x + half <= from || feet.x - half >= to;
                assert!(
                    clear && mirrored,
                    "{width}x{height}: {at} shows at {feet}, the button from {left}, {top}"
                );
            }
        }
        assert!(talk_inset(Vec2::new(1600.0, 720.0)) > 200.0);
    }

    /// Left-handed players walk with the right thumb: Talk is under the
    /// left, and the hint stays in the middle.
    #[test]
    fn the_talk_button_is_under_the_thumb_that_does_not_walk() {
        let mut app = app();
        app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
        app.world_mut().spawn((
            MainCamera,
            Transform::default(),
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        let sides = |app: &mut App, left_handed: bool| {
            app.world_mut().resource_mut::<PlayerProfile>().settings.left_handed = left_handed;
            // Settings is another screen: the camp opens anew after it.
            for screen in [GameState::Settings, GameState::Hearth] {
                app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
                app.update();
            }
            let mut items = app.world_mut().query::<(&Item, &Node)>();
            let talk = items.iter(app.world()).find(|(item, _)| **item == Item::Talk).unwrap().1.clone();
            let mut hints = app.world_mut().query_filtered::<&Node, With<WalkHint>>();
            let hint = hints.single(app.world()).unwrap();
            assert_eq!((hint.left, hint.right), (px(0), px(0)));
            assert_eq!(hint.justify_content, JustifyContent::Center);
            (talk.left, talk.right)
        };
        let inset = px(talk_inset(Vec2::new(1280.0, 720.0)));
        assert_eq!(sides(&mut app, false), (Val::Auto, inset));
        assert_eq!(sides(&mut app, true), (inset, Val::Auto));
    }

    pub(super) fn stand_by(app: &mut App, npc: NpcId) {
        let at = app.world().resource::<Tuning>().hub.spec(npc).unwrap().at;
        app.world_mut().resource_mut::<CampHero>().at = Some((at.0 + 5.0, at.1));
        app.update();
    }

    #[test]
    fn every_npc_opens_its_screen_on_the_second_talk() {
        for &npc in NpcId::ALL {
            let mut app = app();
            stand_by(&mut app, npc);
            press(&mut app, Item::Talk);
            assert!(screens(&mut app).is_empty(), "{npc:?}: the first talk greets");
            assert_eq!(app.world().resource::<CampHero>().talking.map(|(who, _)| who), Some(npc));
            press(&mut app, Item::Talk);
            match opens(npc) {
                Some(screen) => assert_eq!(screens(&mut app), [ChangeScreen(screen)], "{npc:?}"),
                None => assert_eq!(npc, NpcId::NoticeBoard),
            }
        }
    }

    /// After a flight the bowl rests: it says for how long and leads nowhere,
    /// then leads to the vale again.
    #[test]
    fn the_bowl_rests_after_a_flight() {
        let mut app = app();
        let now = 1_800_000_000;
        let rules = app.world().resource::<Tuning>().bond.flight.clone();
        app.world_mut().resource_mut::<PlayerProfile>().flights.land(now, &rules);
        app.world_mut().resource_mut::<Today>().now = now + 60;
        stand_by(&mut app, NpcId::SparkBowl);
        press(&mut app, Item::Talk);
        let bubble = |app: &mut App| {
            let mut texts = app.world_mut().query_filtered::<&Text, With<BubbleText>>();
            texts.single(app.world()).unwrap().0.clone()
        };
        let lang = app.world().resource::<Language>().0;
        assert_eq!(bubble(&mut app), say_with(lang, Key::FlightRests, &[&3, &59]));
        press(&mut app, Item::Talk);
        assert!(screens(&mut app).is_empty());
        app.world_mut().resource_mut::<Today>().now = now + u64::from(rules.rest_hours) * 3_600;
        app.update();
        assert_eq!(bubble(&mut app), say_with(lang, Key::FlightStreak, &[&2, &rules.streak_bonus(2)]));
        press(&mut app, Item::Talk);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::EmberVale)]);
    }

    /// Every time the camp opens, it is covered while it is raised, however
    /// long that frame takes, then fades in and is left uncovered.
    #[test]
    fn the_camp_fades_in_each_time_it_opens() {
        fn veil(app: &mut App) -> Option<f32> {
            let mut veils = app.world_mut().query_filtered::<&BackgroundColor, With<Veil>>();
            veils.iter(app.world()).next().map(|color| color.0.alpha())
        }
        let mut app = app();
        for _ in 0..2 {
            let step =
                |ms| bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(ms));
            assert_eq!(veil(&mut app), Some(1.0));
            // A phone's long frames.
            app.insert_resource(step(200));
            app.update();
            assert_eq!(veil(&mut app), Some(1.0), "covered while the camp is raised");
            app.insert_resource(step(16));
            let mut seen = vec![1.0];
            while let Some(alpha) = veil(&mut app) {
                seen.push(alpha);
                assert!(seen.len() < 30, "lifted in under half a second");
                app.update();
            }
            assert!(seen.is_sorted_by(|a, b| a >= b) && seen.len() > 8, "a fade: {seen:?}");
            for screen in [GameState::Forge, GameState::Hearth] {
                app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
                app.update();
            }
        }
    }

    #[test]
    fn the_gate_starts_a_run_through_the_hero_screen_and_the_alchemist_returns_here() {
        assert_eq!(opens(NpcId::RealmGate), Some(GameState::Heroes));
        let mut app = app();
        stand_by(&mut app, NpcId::Alchemist);
        press(&mut app, Item::Talk);
        press(&mut app, Item::Talk);
        assert_eq!(app.world().resource::<PotionsReturn>().0, GameState::Hearth);
    }

    /// After a first run one press sets out with the last loadout (#710); a new
    /// player has no such button, nor does the key do anything.
    #[test]
    fn a_returning_player_sets_out_again_at_one_press() {
        let mut app = app();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyR);
        app.insert_resource(keys);
        app.update();
        let has_button = |app: &mut App| {
            let mut items = app.world_mut().query::<&Item>();
            items.iter(app.world()).any(|item| *item == Item::Again)
        };
        assert!(!has_button(&mut app) && screens(&mut app).is_empty());

        app.insert_resource(ButtonInput::<KeyCode>::default());
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.stats.runs = 1;
        // No question about the play stats stands in the way.
        profile.settings.analytics_asked = true;
        for screen in [GameState::Forge, GameState::Hearth] {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
        }
        assert!(has_button(&mut app));
        screens(&mut app);
        press(&mut app, Item::Again);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::InRun)]);
        // The key too, unless it asks the browser for a reload.
        for (held, wanted) in [(None, 1), (Some(KeyCode::ControlLeft), 0)] {
            let mut keys = ButtonInput::<KeyCode>::default();
            held.into_iter().chain([KeyCode::KeyR]).for_each(|key| keys.press(key));
            app.insert_resource(keys);
            app.update();
            assert_eq!(screens(&mut app).len(), wanted, "{held:?}");
        }
    }

    /// The camp shows through everyone's and every sign's tap area.
    #[test]
    fn no_box_hides_a_figure_or_a_sign() {
        let mut app = app();
        app.update();
        app.update();
        let mut boxes = app.world_mut().query::<(&Item, &BackgroundColor)>();
        let over: Vec<_> = boxes
            .iter(app.world())
            .filter(|(item, _)| matches!(item, Item::Npc(_) | Item::Sign(_)))
            .map(|(_, fill)| fill.0)
            .collect();
        assert!(over.len() > HubTable::shipped().signs.len());
        assert!(over.iter().all(|&fill| fill == Color::NONE), "{over:?}");
    }

    /// A tap on a sign walks the hero there, and the place is named as they
    /// come in; the one the camp opens in is not.
    #[test]
    fn a_sign_leads_to_its_place_which_is_named_on_the_way_in() {
        let mut app = app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        let title = |app: &mut App| {
            let mut titles = app.world_mut().query::<(&PlaceTitle, &Visibility, &Children)>();
            let (_, shown, children) = titles.single(app.world()).unwrap();
            (*shown == Visibility::Inherited).then(|| app.world().get::<Text>(children[0]).unwrap().0.clone())
        };
        app.update();
        assert_eq!(title(&mut app), None);
        let hub = HubTable::shipped();
        let sign = hub.signs.iter().position(|sign| sign.to == PlaceId::Meadow).unwrap();
        press(&mut app, Item::Sign(sign));
        for _ in 0..600 {
            app.update();
            if title(&mut app).is_some() {
                break;
            }
        }
        let at = app.world().resource::<CampHero>().at.unwrap();
        assert_eq!(hub.place_at(at), Some(PlaceId::Meadow));
        let lang = app.world().resource::<Language>().0;
        assert_eq!(title(&mut app), Some(upper(lang, &say(lang, Key::PlaceName(PlaceId::Meadow)))));
    }

    #[test]
    fn talking_far_from_anyone_does_nothing_and_a_tap_walks_over_and_greets() {
        let mut app = app();
        press(&mut app, Item::Talk);
        assert!(screens(&mut app).is_empty());
        assert_eq!(app.world().resource::<CampHero>().talking, None);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        press(&mut app, Item::Npc(NpcId::Chronicler));
        // Walk there, a frame at a time.
        for _ in 0..2_000 {
            app.update();
            if app.world().resource::<CampHero>().talking.is_some() {
                break;
            }
        }
        let hero = *app.world().resource::<CampHero>();
        assert_eq!(hero.talking.map(|(who, _)| who), Some(NpcId::Chronicler), "{hero:?}");
    }

    #[test]
    fn the_keys_walk_across_the_screen_and_never_move_the_focus_off_talk() {
        let mut app = app();
        app.add_plugins(crate::menu::plugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        app.update();
        // D, as the input adapter hands it on: turned onto the run's ground.
        let right = emberbound_core::ViewAngle::get().steer(Vec2::X);
        app.world_mut()
            .resource_mut::<CommandQueue>()
            .set_live(emberbound_domain::command::Intent { movement: (right.x, right.y), ..default() });
        let before = app.world().resource::<CampHero>().at.unwrap();
        app.update();
        app.update();
        let after = app.world().resource::<CampHero>().at.unwrap();
        assert!(after.0 > before.0 && (after.1 - before.1).abs() < 1e-3, "{before:?} -> {after:?}");

        // S, then Enter: the menu's keys may not open Settings.
        app.world_mut().resource_mut::<emberbound_core::MenuInput>().navigate = IVec2::new(0, -1);
        app.update();
        app.update();
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let talk = items.iter(app.world()).find(|(_, item)| **item == Item::Talk).map(|(entity, _)| entity);
        assert_eq!(app.world().resource::<crate::menu::MenuFocus>().0, talk, "the focus stays on Talk");
        app.world_mut().resource_mut::<emberbound_core::MenuInput>().navigate = IVec2::ZERO;
        app.world_mut().resource_mut::<emberbound_core::MenuInput>().confirm = true;
        app.update();
        assert!(!screens(&mut app).contains(&ChangeScreen(GameState::Settings)));
    }

    #[test]
    fn back_finds_the_hero_where_they_talked() {
        let mut app = app();
        stand_by(&mut app, NpcId::Smith);
        let at = app.world().resource::<CampHero>().at;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Forge);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Hearth);
        app.update();
        assert_eq!(app.world().resource::<CampHero>().at, at);
    }

    #[test]
    fn the_board_shows_the_days_missions_while_it_is_read() {
        use emberbound_domain::missions::{Deed, Subject};
        let mut app = app();
        let mission = |deed| Mission { deed, about: Subject::Any, goal: 40, done: 0, pay: 3 };
        let post = |app: &mut App, day: u32, deed| {
            app.world_mut().resource_mut::<PlayerProfile>().daily.post(day, vec![mission(deed)]);
            app.update();
            app.update();
        };
        let card = |app: &mut App| {
            *app.world_mut().query_filtered::<&Visibility, With<DailyCard>>().single(app.world()).unwrap()
        };
        let says = |app: &mut App, words: &str| {
            app.world_mut().query::<&Text>().iter(app.world()).any(|text| text.0.contains(words))
        };
        post(&mut app, 5, Deed::Dodges);
        assert_eq!(card(&mut app), Visibility::Hidden);
        stand_by(&mut app, NpcId::NoticeBoard);
        assert_eq!(card(&mut app), Visibility::Hidden, "passing by shows nothing");
        press(&mut app, Item::Talk);
        assert_eq!(card(&mut app), Visibility::Inherited);
        assert!(says(&mut app, "40 PERFECT DODGES") && says(&mut app, "0/40"));
        // Past midnight, the new day's are up.
        post(&mut app, 6, Deed::Slay);
        assert_eq!(card(&mut app), Visibility::Inherited);
        assert!(says(&mut app, "SLAY 40 MONSTERS") && !says(&mut app, "PERFECT DODGES"));
        press(&mut app, Item::Talk);
        app.update();
        assert_eq!(card(&mut app), Visibility::Hidden, "the second press puts it away, and starts nothing");
        assert!(screens(&mut app).is_empty());
        // So does walking off.
        press(&mut app, Item::Talk);
        assert_eq!(card(&mut app), Visibility::Inherited);
        app.world_mut().resource_mut::<CampHero>().at = Some(HubTable::shipped().start);
        app.update();
        assert_eq!(card(&mut app), Visibility::Hidden);
    }

    /// Whoever is new has a mark, and people arrive as runs are played.
    #[test]
    fn a_new_player_finds_a_few_people_and_more_come() {
        let people = |app: &mut App| {
            let mut items = app.world_mut().query::<&Item>();
            items.iter(app.world()).filter(|item| matches!(item, Item::Npc(_))).count()
        };
        let mut app = newcomer();
        let hub = HubTable::shipped();
        assert_eq!(people(&mut app), hub.shown(0).count());
        app.world_mut().resource_mut::<PlayerProfile>().stats.runs = 1;
        for screen in [GameState::Forge, GameState::Hearth] {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
        }
        assert_eq!(people(&mut app), hub.shown(1).count());
        assert!(hub.shown(1).count() > hub.shown(0).count());
    }
}
