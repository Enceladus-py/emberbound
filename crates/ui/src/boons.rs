//! Boon choice overlay: shown while [`RunPhase::ChoosingBoon`]. Pick with
//! the number keys (via [`MenuInput`]), a tap or a click; each pick is sent
//! as a [`Command::ChooseBoon`], which the app carries out.
//!
//! Each card wears its rarity: a coloured frame and ribbon, a medallion
//! with the boon's pixel-art icon, its aspect, any curse in flame red and
//! how many times it has been taken. Cards rise in one after another, lift
//! under the pointer, and legendary frames smoulder.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    BoonGlyph, BoonOffer, BoonStep, CommandQueue, GameState, HeroState, Language, MenuInput, RunPhase,
    SpriteId, SpriteLibrary, Tuning,
};
use emberbound_domain::boons::{Boon, BoonTable, Rarity};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::synergy::SynergyTable;
use emberbound_pixelart::UiIcon;

use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, say, say_with, text_shadow, ui_icon};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(RunPhase::ChoosingBoon), spawn_overlay)
        .add_systems(
            Update,
            (
                (choose_by_key, choose_by_tap, reroll_by_tap, banish_by_tap).in_set(BoonStep::Choose),
                rebuild_cards,
                animate_cards,
                show_rerolls,
                show_banishes,
            )
                .run_if(in_state(RunPhase::ChoosingBoon)),
        )
        .add_observer(choose_by_click)
        .add_observer(reroll_by_click)
        .add_observer(banish_by_click)
        .add_observer(hover_card)
        .add_observer(leave_card);
}

const CARD_WIDTH: f32 = 316.0;
const CARD_PADDING: f32 = 16.0;
const ICON_SCALE: f32 = 2.0;
/// The most stacks shown as pips under a card; more read as words.
const MAX_PIPS: u32 = 6;
/// Seconds between the entrances of neighbouring cards, and of one entrance.
const STAGGER: f32 = 0.09;
const ENTRANCE: f32 = 0.32;
/// How far a card rises from as it enters, and lifts when hovered.
const RISE: f32 = 46.0;
const HOVER_LIFT: f32 = 8.0;

/// The row that holds the cards; its children are rebuilt per offer.
#[derive(Component)]
struct CardRow;

/// The button that trades the offer for a fresh one, while the run has a
/// reroll left.
#[derive(Component)]
struct RerollButton;

/// The button that arms a banish, while the run has one left: armed, the
/// next card picked is struck from the run instead of taken.
#[derive(Component, Default)]
struct BanishButton {
    armed: bool,
}

/// A card offering one boon, and its animation state.
#[derive(Component)]
struct BoonCard {
    boon: Boon,
    rarity: Rarity,
    /// Seconds since the card started entering (negative = still waiting).
    age: f32,
    hovered: bool,
    /// Eased hover amount, `0..=1`.
    lift: f32,
}

pub(crate) fn rarity_color(rarity: Rarity) -> Color {
    match rarity {
        Rarity::Common => theme::MUTED,
        Rarity::Rare => theme::FROST,
        Rarity::Legendary => theme::XP,
    }
}

/// The picture on each boon's card.
pub(crate) fn glyph(boon: Boon) -> BoonGlyph {
    match boon {
        Boon::WhettedEdge => BoonGlyph::Whetstone,
        Boon::WardensVigor => BoonGlyph::ShieldHeart,
        Boon::Fleetfoot => BoonGlyph::WingedBoot,
        Boon::KeenEye => BoonGlyph::Eye,
        Boon::EmberHeart => BoonGlyph::FlameHeart,
        Boon::Wingbeat => BoonGlyph::Wing,
        Boon::Lodestone => BoonGlyph::Magnet,
        Boon::Scalemail => BoonGlyph::Scales,
        Boon::SweepingArc => BoonGlyph::Crescent,
        Boon::Kindling => BoonGlyph::Campfire,
        Boon::Fervor => BoonGlyph::QuickSword,
        Boon::Stokedflame => BoonGlyph::Bellows,
        Boon::EmberWake => BoonGlyph::FlameSteps,
        Boon::Thornhide => BoonGlyph::Thorns,
        Boon::SanguineEdge => BoonGlyph::BloodBlade,
        Boon::CrescentWave => BoonGlyph::Wave,
        Boon::TwinFlame => BoonGlyph::TwinFlames,
        Boon::LastStand => BoonGlyph::CrackedShield,
        Boon::MoltenHeart => BoonGlyph::MoltenHeart,
        Boon::PhoenixFeather => BoonGlyph::Feather,
        Boon::EmberTithe => BoonGlyph::EmberPile,
        Boon::Wildfire => BoonGlyph::BurningSkull,
        Boon::Hearthkeeper => BoonGlyph::Hearth,
        // Run variety: new kut.
        Boon::ErliksThirst => BoonGlyph::Chalice,
        Boon::MercyStroke => BoonGlyph::Axe,
        Boon::Smoulder => BoonGlyph::BurningBlade,
        Boon::Rimebite => BoonGlyph::FrostFang,
        Boon::EmberHalo => BoonGlyph::Halo,
        Boon::TengrisWrath => BoonGlyph::FallingStar,
        Boon::AsenasFury => BoonGlyph::ClawMarks,
        Boon::Dragonbane => BoonGlyph::PiercedScale,
        Boon::EmberWard => BoonGlyph::EmberShield,
        Boon::Stormcall => BoonGlyph::Lightning,
        Boon::SecondWind => BoonGlyph::HeartArrow,
        Boon::RamsHorn => BoonGlyph::RamHorn,
        Boon::FalconsTalon => BoonGlyph::Talon,
        Boon::HeavyHand => BoonGlyph::Anvil,
        Boon::BloodPact => BoonGlyph::OathDagger,
        Boon::WindbornPact => BoonGlyph::Whirlwind,
        Boon::Tailwind => BoonGlyph::Gust,
        Boon::DeepRoots => BoonGlyph::Roots,
        Boon::EmberHoard => BoonGlyph::EmberChest,
        Boon::KinshipOfWyrms => BoonGlyph::DragonEgg,
        Boon::ScorchingBreath => BoonGlyph::FireBreath,
        Boon::UmaysGrace => BoonGlyph::WingedHeart,
        Boon::Dawnblade => BoonGlyph::EvolvedDawnblade,
        Boon::Skypiercer => BoonGlyph::EvolvedSkypiercer,
        Boon::InfernoMaw => BoonGlyph::EvolvedInfernoMaw,
        Boon::StormVolley => BoonGlyph::EvolvedStormVolley,
        Boon::SunWheel => BoonGlyph::EvolvedSunWheel,
        Boon::Earthshaker => BoonGlyph::EvolvedEarthshaker,
        Boon::ShadowRend => BoonGlyph::EvolvedShadowRend,
        Boon::ElderBond => BoonGlyph::EvolvedElderBond,
        Boon::Thunderhead => BoonGlyph::Thunderhead,
        Boon::FrostNova => BoonGlyph::FrostNova,
    }
}

fn spawn_overlay(
    mut commands: Commands,
    offer: Res<BoonOffer>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
) {
    commands.spawn((
        // The phase exit removes it; the run-scoped tag is a safety net.
        DespawnOnExit(RunPhase::ChoosingBoon),
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::BOONS),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(4),
            padding: px(20).all(),
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.86)),
        children![
            (
                // A boss chest's offer, of rare and legendary kut, says so.
                label(
                    say(language.0, if hero.chests > 0 { Key::ChestOffer } else { Key::LevelUp }),
                    HEADER_SIZE,
                    theme::XP
                ),
                TextShadow { color: theme::FLAME.with_alpha(0.7), ..text_shadow(HEADER_SIZE) }
            ),
            label(
                match hero.kut_doses(&tuning) {
                    1 => say_with(language.0, Key::ChooseBoon, &[&hero.progress.level()]),
                    doses => {
                        say_with(language.0, Key::ChooseBoonDoses, &[&hero.progress.level(), &doses])
                    }
                },
                font::SMALL,
                theme::MUTED
            ),
            (
                CardRow,
                Node {
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Stretch,
                    column_gap: px(24),
                    margin: UiRect::vertical(px(14)),
                    ..default()
                },
                cards(&offer, &hero, &tuning.boons, &tuning.synergies, &library, language.0),
            ),
            (
                Node { column_gap: px(16), ..default() },
                children![
                    reroll_button(hero.rerolls, language.0, &library),
                    banish_button(hero.banishes, language.0, &library)
                ],
            ),
        ],
    ));
}

/// A quiet pill under the cards: an icon and its words.
fn pill(icon: UiIcon, words: String, library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        pill_node(),
        BackgroundColor(theme::PANEL.with_alpha(0.9)),
        BorderColor::all(theme::PANEL_BORDER),
        children![ui_icon(library, icon, 2.0, theme::MUTED), label(words, font::SMALL, theme::PARCHMENT)],
    )
}

fn pill_node() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(8),
        padding: UiRect::new(px(12), px(18), px(6), px(6)),
        border: px(2).all(),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

/// The banish button, hidden once the run has none left.
fn banish_button(left: u32, lang: Lang, library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        BanishButton::default(),
        if left > 0 { Visibility::Inherited } else { Visibility::Hidden },
        pill(UiIcon::Banish, say_with(lang, Key::BanishBoons, &[&left]), library),
    )
}

/// Keeps the banish button's words (its count, or the ask to pick a card
/// once armed) and frame, and hides it once none are left.
fn show_banishes(
    hero: Res<HeroState>,
    language: Res<Language>,
    mut buttons: Query<(Ref<BanishButton>, &mut Visibility, &mut BorderColor, &Children)>,
    mut texts: Query<&mut Text>,
) {
    for (button, mut visibility, mut border, children) in &mut buttons {
        if !hero.is_changed() && !button.is_changed() {
            continue;
        }
        let wanted = if hero.banishes > 0 { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(wanted);
        border.set_if_neq(BorderColor::all(if button.armed { theme::FLAME } else { theme::PANEL_BORDER }));
        let words = if button.armed {
            say(language.0, Key::BanishPick)
        } else {
            say_with(language.0, Key::BanishBoons, &[&hero.banishes])
        };
        for child in children.iter() {
            if let Ok(mut text) = texts.get_mut(child) {
                crate::widgets::set_text(&mut text, words.clone());
            }
        }
    }
}

/// Arms the banish, or lays it down again.
fn toggle_banish(button: &mut BanishButton, hero: &HeroState) {
    button.armed = hero.banishes > 0 && !button.armed;
}

/// Fingers arm the banish through [`MenuInput::tap`], as they pick cards.
fn banish_by_tap(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(&mut BanishButton, &ComputedNode, &UiGlobalTransform, &InheritedVisibility)>,
    hero: Res<HeroState>,
) {
    let Some(tap) = intent.tap else { return };
    let point = tap * window.scale_factor();
    for (mut button, node, transform, visible) in &mut buttons {
        if visible.get() && node.contains_point(*transform, point) {
            toggle_banish(&mut button, &hero);
        }
    }
}

/// Mouse clicks on the banish button; touches go through [`banish_by_tap`].
fn banish_by_click(click: On<PointerClick>, mut buttons: Query<&mut BanishButton>, hero: Res<HeroState>) {
    if !click.pointer.id.is_touch()
        && let Ok(mut button) = buttons.get_mut(click.event_target())
    {
        toggle_banish(&mut button, &hero);
    }
}

/// The reroll button, hidden once the run has none left.
fn reroll_button(left: u32, lang: Lang, library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        RerollButton,
        if left > 0 { Visibility::Inherited } else { Visibility::Hidden },
        pill(UiIcon::Reroll, say_with(lang, Key::RerollBoons, &[&left]), library),
    )
}

/// Keeps the reroll button's count, and hides it once none are left.
fn show_rerolls(
    hero: Res<HeroState>,
    language: Res<Language>,
    mut buttons: Query<(&mut Visibility, &Children), With<RerollButton>>,
    mut texts: Query<&mut Text>,
) {
    if !hero.is_changed() {
        return;
    }
    for (mut visibility, children) in &mut buttons {
        let wanted = if hero.rerolls > 0 { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
        for child in children.iter() {
            if let Ok(mut text) = texts.get_mut(child) {
                crate::widgets::set_text(&mut text, say_with(language.0, Key::RerollBoons, &[&hero.rerolls]));
            }
        }
    }
}

/// Asks for a fresh offer, unless the ask is already waiting.
fn reroll(queue: &mut CommandQueue, hero: &HeroState) {
    if hero.rerolls > 0 && !queue.has_waiting(&Command::RerollBoons) {
        queue.push_back(Command::RerollBoons);
    }
}

/// Fingers reroll through [`MenuInput::tap`], as they pick cards.
fn reroll_by_tap(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<RerollButton>>,
    hero: Res<HeroState>,
    mut queue: ResMut<CommandQueue>,
) {
    let Some(tap) = intent.tap else { return };
    let point = tap * window.scale_factor();
    if buttons
        .iter()
        .any(|(node, transform, visible)| visible.get() && node.contains_point(*transform, point))
    {
        reroll(&mut queue, &hero);
    }
}

/// Mouse clicks on the reroll button; touches go through [`reroll_by_tap`].
fn reroll_by_click(
    click: On<PointerClick>,
    buttons: Query<(), With<RerollButton>>,
    hero: Res<HeroState>,
    mut queue: ResMut<CommandQueue>,
) {
    if !click.pointer.id.is_touch() && buttons.contains(click.event_target()) {
        reroll(&mut queue, &hero);
    }
}

fn cards(
    offer: &BoonOffer,
    hero: &HeroState,
    boons: &BoonTable,
    synergies: &SynergyTable,
    library: &SpriteLibrary,
    lang: Lang,
) -> impl Bundle + use<> {
    let built: Vec<_> = offer
        .0
        .iter()
        .enumerate()
        .map(|(index, boon)| card(index, *boon, hero, boons, synergies, library, lang))
        .collect();
    Children::spawn(SpawnIter(built.into_iter()))
}

fn card(
    index: usize,
    boon: Boon,
    hero: &HeroState,
    boons: &BoonTable,
    synergies: &SynergyTable,
    library: &SpriteLibrary,
    lang: Lang,
) -> impl Bundle + use<> {
    let rarity = boons.rarity(boon);
    let color = rarity_color(rarity);
    let owned = hero.stats.stacks(boon);
    let kind =
        if boons.is_evolution(boon) { say(lang, Key::Evolution) } else { say(lang, Key::Rarity(rarity)) };
    (
        BoonCard { boon, rarity, age: -(index as f32) * STAGGER, hovered: false, lift: 0.0 },
        Node {
            width: px(CARD_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            padding: px(CARD_PADDING).all(),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        // A wash of the rarity's colour from the top, so the kind of card
        // reads at a glance without a band across it.
        BackgroundColor(theme::PANEL),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::new(color.with_alpha(0.16), percent(0)),
            ColorStop::new(color.with_alpha(0.0), percent(45)),
        ])),
        BorderColor::all(color),
        UiTransform::from_translation(Val2::px(0.0, RISE)),
        // Hidden until its turn to enter comes.
        Visibility::Hidden,
        Children::spawn((
            Spawn(heading(boon, kind, color, library, lang)),
            Spawn(rule()),
            Spawn(label(say(lang, Key::BoonDescription(boon)), font::BODY, theme::PARCHMENT)),
            Spawn(curse(boon, lang)),
            Spawn(synergy_line(boon, hero, synergies, lang)),
            Spawn(footer(index, u32::from(owned), boons.max_stacks(boon).map(u32::from), lang)),
        )),
    )
}

/// The size of the overlay's "Level up": a step under a headline, so the
/// cards keep the room.
const HEADER_SIZE: f32 = 48.0;

/// The card's top: the kut's icon beside its name, and under the name its
/// kind (rarity or evolution) and aspect.
fn heading(
    boon: Boon,
    kind: String,
    color: Color,
    library: &SpriteLibrary,
    lang: Lang,
) -> impl Bundle + use<> {
    let tags = format!("{kind}  -  {}", say(lang, Key::Aspect(boon.aspect())));
    (
        Node { align_items: AlignItems::Center, column_gap: px(12), ..default() },
        children![
            medallion(boon, color, library),
            (
                Node { flex_direction: FlexDirection::Column, row_gap: px(4), flex_grow: 1.0, ..default() },
                children![
                    label(say(lang, Key::BoonTitle(boon)), font::BODY, theme::PARCHMENT),
                    label(tags, font::SMALL, color),
                ],
            ),
        ],
    )
}

/// A faint line between the card's heading and its words.
fn rule() -> impl Bundle {
    (Node { height: px(2), ..default() }, BackgroundColor(theme::PANEL_BORDER.with_alpha(0.8)))
}

/// The kut's icon on a round plate ringed in the rarity colour.
fn medallion(boon: Boon, color: Color, library: &SpriteLibrary) -> impl Bundle + use<> {
    let icon = library.size(SpriteId::BoonGlyphs) * ICON_SCALE;
    let plate = icon.x + 16.0;
    (
        Node {
            width: px(plate),
            height: px(plate),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: px(2).all(),
            border_radius: BorderRadius::MAX,
            flex_shrink: 0.0,
            ..default()
        },
        // A plate tinted by the rarity, light enough for the icon's dark
        // outline to read against it.
        BackgroundColor(theme::PANEL_BORDER.mix(&color, 0.22)),
        BorderColor::all(color.with_alpha(0.7)),
        children![(
            ImageNode::from_atlas_image(
                library.image(SpriteId::BoonGlyphs),
                TextureAtlas { layout: library.layout(SpriteId::BoonGlyphs), index: glyph(boon) as usize },
            ),
            Node { width: px(icon.x), height: px(icon.y), ..default() },
            Pickable::IGNORE,
        )],
    )
}

/// A cursed boon's price, or nothing.
fn curse(boon: Boon, lang: Lang) -> impl Bundle {
    let text = if boon.is_cursed() {
        say_with(lang, Key::Curse, &[&say(lang, Key::BoonCurse(boon))])
    } else {
        String::new()
    };
    (label(text, font::SMALL, theme::FLAME), shown_if(boon.is_cursed()))
}

/// Takes a node out of the layout when it has nothing to show.
fn shown_if(shown: bool) -> Node {
    Node { display: if shown { Display::Flex } else { Display::None }, ..default() }
}

/// Run variety: the synergy taking it would awaken (in gold), or those it
/// brings closer, or nothing.
fn synergy_line(boon: Boon, hero: &HeroState, synergies: &SynergyTable, lang: Lang) -> impl Bundle + use<> {
    let (line, completes) = crate::synergies::card_line(boon, &hero.stats, synergies, lang);
    let color = if completes { theme::XP } else { theme::EMBER.with_alpha(0.85) };
    let shown = !line.is_empty();
    (label(line, font::SMALL, color), shown_if(shown))
}

/// How the card's stacks read: as pips, one lit per stack taken and the
/// one this pick would add glowing, when the kut has a small cap; as words
/// otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stacks {
    Pips { owned: u32, max: u32 },
    Words(Key),
}

fn stacks(owned: u32, max: Option<u32>) -> Stacks {
    match max {
        Some(1) => Stacks::Words(Key::OncePerRun),
        Some(max) if max <= MAX_PIPS => Stacks::Pips { owned: owned.min(max), max },
        Some(_) | None if owned == 0 => Stacks::Words(Key::New),
        _ => Stacks::Words(Key::Owned),
    }
}

/// How often it has been taken, and the key that picks it (touch players
/// tap the card instead).
fn footer(index: usize, owned: u32, max: Option<u32>, lang: Lang) -> impl Bundle + use<> {
    let key = Key::CardHotkey(index.min(2) as u8);
    let (pips, words) = match stacks(owned, max) {
        // A kut not yet taken says so beside its pips.
        Stacks::Pips { owned, max } => (
            (0..max).map(|pip| pip_node(pip, owned)).collect(),
            if owned == 0 { say(lang, Key::New) } else { String::new() },
        ),
        Stacks::Words(Key::Owned) => (Vec::new(), say_with(lang, Key::Owned, &[&owned])),
        Stacks::Words(words) => (Vec::new(), say(lang, words)),
    };
    (
        Node {
            width: percent(100),
            margin: UiRect::top(Val::Auto),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        },
        Children::spawn((
            Spawn((
                Node { column_gap: px(6), align_items: AlignItems::Center, ..default() },
                Children::spawn(SpawnIter(pips.into_iter())),
            )),
            Spawn((
                label(words, font::SMALL, theme::EMBER),
                Node { margin: UiRect::right(Val::Auto), ..default() },
            )),
            Spawn((label("", font::BODY, theme::EMBER), DeviceText { keyboard: key, touch: None })),
        )),
    )
}

/// The `pip`th of a kut's stacks, `owned` of them taken: lit when taken,
/// glowing when it is the one this card adds, hollow after.
fn pip_node(pip: u32, owned: u32) -> (Node, BackgroundColor, BorderColor) {
    let (fill, border) = if pip < owned {
        (theme::EMBER, theme::EMBER)
    } else if pip == owned {
        (theme::XP.with_alpha(0.35), theme::XP)
    } else {
        (Color::NONE, theme::PANEL_BORDER)
    };
    (
        Node {
            width: px(12),
            height: px(12),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(border),
    )
}

/// The app may refill the offer without leaving the phase (several levels
/// gained at once): swap the cards for the new offer.
fn rebuild_cards(
    mut commands: Commands,
    offer: Res<BoonOffer>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    row: Single<Entity, With<CardRow>>,
) {
    if offer.is_changed() {
        commands.entity(*row).despawn_related::<Children>().insert(cards(
            &offer,
            &hero,
            &tuning.boons,
            &tuning.synergies,
            &library,
            language.0,
        ));
    }
}

/// Entrance, hover lift and the smoulder of legendary frames.
fn animate_cards(
    time: Res<Time>,
    mut cards: Query<(&mut BoonCard, &mut UiTransform, &mut Visibility, &mut BorderColor)>,
) {
    let dt = time.delta_secs();
    let ease = 1.0 - (-14.0 * dt).exp();
    for (mut card, mut transform, mut visibility, mut border) in &mut cards {
        card.age += dt;
        if card.age < 0.0 {
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let entered = (card.age / ENTRANCE).min(1.0);
        // Ease-out-back: overshoots a touch, then settles.
        let t = entered - 1.0;
        let enter = 1.0 + 2.7 * t * t * t + 1.7 * t * t;
        let target_lift = if card.hovered { 1.0 } else { 0.0 };
        card.lift += (target_lift - card.lift) * ease;

        let rise = RISE * (1.0 - enter) - HOVER_LIFT * card.lift;
        let scale = 0.9 + 0.1 * enter + 0.04 * card.lift;
        transform.translation = Val2::px(0.0, rise);
        transform.scale = Vec2::splat(scale);

        let rarity = card.rarity;
        let base = rarity_color(rarity);
        let color = if rarity == Rarity::Legendary {
            let glow = 0.5 + 0.5 * (time.elapsed_secs() * 4.0).sin();
            base.mix(&theme::FLAME, glow * 0.6)
        } else if card.hovered {
            theme::EMBER
        } else {
            base
        };
        border.set_if_neq(BorderColor::all(color));
    }
}

/// Sends a pick of the card at `index`, unless one is already waiting: a
/// key, a tap and a click in the same frame make one pick, not three.
/// With the banish armed, the card is struck instead, and the banish is
/// laid down again.
fn pick(queue: &mut CommandQueue, index: usize, banish: &mut Query<&mut BanishButton>) {
    let mut armed = false;
    for mut button in banish.iter_mut() {
        if button.armed {
            button.armed = false;
            armed = true;
        }
    }
    let command = if armed { Command::BanishBoon { index } } else { Command::ChooseBoon { index } };
    if !queue.has_waiting(&command) {
        queue.push_back(command);
    }
}

fn choose_by_key(
    intent: Res<MenuInput>,
    offer: Res<BoonOffer>,
    mut queue: ResMut<CommandQueue>,
    mut banish: Query<&mut BanishButton>,
) {
    if let Some(index) = intent.choice.filter(|index| *index < offer.0.len()) {
        pick(&mut queue, index, &mut banish);
    }
}

/// The card's place in the current offer.
fn index_of(offer: &BoonOffer, boon: Boon) -> Option<usize> {
    offer.0.iter().position(|offered| *offered == boon)
}

/// Fingers choose through [`MenuInput::tap`]: picking can miss a quick
/// tap from a brand-new touch pointer, so the card under the tap is found
/// here instead.
fn choose_by_tap(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    cards: Query<(&BoonCard, &ComputedNode, &UiGlobalTransform)>,
    offer: Res<BoonOffer>,
    mut queue: ResMut<CommandQueue>,
    mut banish: Query<&mut BanishButton>,
) {
    let Some(tap) = intent.tap else { return };
    // Layout is in physical pixels; taps are logical.
    let point = tap * window.scale_factor();
    if let Some((card, ..)) =
        cards.iter().find(|(card, node, transform)| card.age > 0.0 && node.contains_point(**transform, point))
        && let Some(index) = index_of(&offer, card.boon)
    {
        pick(&mut queue, index, &mut banish);
    }
}

/// Mouse clicks; touches are handled by [`choose_by_tap`].
fn choose_by_click(
    click: On<PointerClick>,
    cards: Query<&BoonCard>,
    offer: Res<BoonOffer>,
    mut queue: ResMut<CommandQueue>,
    mut banish: Query<&mut BanishButton>,
) {
    if click.pointer.id.is_touch() {
        return;
    }
    if let Ok(card) = cards.get(click.event_target())
        && let Some(index) = index_of(&offer, card.boon)
    {
        pick(&mut queue, index, &mut banish);
    }
}

fn hover_card(over: On<PointerOver>, mut cards: Query<&mut BoonCard>) {
    if let Ok(mut card) = cards.get_mut(over.event_target()) {
        card.hovered = true;
    }
}

fn leave_card(out: On<PointerOut>, mut cards: Query<&mut BoonCard>) {
    if let Ok(mut card) = cards.get_mut(out.event_target()) {
        card.hovered = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_caps_read_as_pips_and_the_rest_as_words() {
        assert_eq!(stacks(0, Some(1)), Stacks::Words(Key::OncePerRun));
        assert_eq!(stacks(2, Some(5)), Stacks::Pips { owned: 2, max: 5 });
        assert_eq!(stacks(0, None), Stacks::Words(Key::New));
        assert_eq!(stacks(3, None), Stacks::Words(Key::Owned));
        assert_eq!(stacks(0, Some(20)), Stacks::Words(Key::New));
    }

    /// Every kut wears a picture of its own, and every picture is worn.
    #[test]
    fn every_boon_has_its_own_glyph() {
        let mut seen: Vec<BoonGlyph> = Vec::new();
        for boon in Boon::ALL {
            let picture = glyph(boon);
            assert!(!seen.contains(&picture), "{boon:?} shares {picture:?}");
            seen.push(picture);
        }
        assert_eq!(seen.len(), BoonGlyph::ALL.len());
    }
}
