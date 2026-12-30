//! Skins (#379), reached from the Shop: every hero's skins, bought with
//! Dragon Scales and worn.
//!
//! Along the top of the left side, a tab for each hero (standing in the
//! look they wear) picks whose skins to see. Under it the hero walks in the
//! previewed look, turning through all eight sides, with its name and how
//! rare it is. On the right, the Scales held, and a card for the hero's own
//! look and each skin: the hero standing in it, its name, its tier and what
//! pressing it does (buy it for its price, wear it, or that it is worn).
//!
//! A look owned is worn at its first press. One not owned is previewed by the
//! first press (or by moving the focus onto it) and bought by the next, so
//! no Scales are spent by a stray tap. Wearing a look also picks its hero,
//! so the camp and the next run show it; a hero not unlocked yet keeps it
//! for later, and the screen says so. A skin is shown in the colour it wears
//! (see [`crate::shop`]). Back returns to the Shop.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, dye_colors,
    first_frame_image, hero_cycle, look_sheet, sheet_image, skin_outfit,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang, text};
use emberbound_domain::looks::{LookError, Skin, SkinTier};
use emberbound_domain::profile::{HeroId, Profile};
use emberbound_domain::roster::WeaponId;
use emberbound_pixelart::{self as pixelart, FACINGS, SpriteId};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::heroes::UnlockAll;
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, label, say, say_with, set_text, text_shadow, tinted_sprite_image, title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Skins), open).add_systems(
        Update,
        (rebuild, focus_viewed_tab, choose, follow_focus, go_back, show_preview, spin_preview, refresh)
            .chain()
            .run_if(in_state(GameState::Skins)),
    );
}

/// How many times its size the preview shows the hero.
const PREVIEW_SCALE: f32 = 13.0;
/// The preview's frame: room for the hero and the ground under them.
const PREVIEW_SIZE: f32 = 250.0;
/// A hero tab, and how big its hero stands in it.
const TAB_SIZE: f32 = 58.0;
const TAB_SCALE: f32 = 3.0;
const TAB_GAP: f32 = 8.0;
/// The left side: the tabs over the preview.
const LEFT_WIDTH: f32 = 6.0 * TAB_SIZE + 5.0 * TAB_GAP;
/// A skin's card, two to a row, and how big its hero stands in it.
const CARD_WIDTH: f32 = 372.0;
const CARD_HEIGHT: f32 = 116.0;
const CARD_SCALE: f32 = 5.0;
const CARDS_PER_ROW: usize = 2;
const CARD_GAP: f32 = 12.0;
/// The walk's pace in the preview, and how many steps it takes on one side
/// before turning to the next.
const PREVIEW_FPS: f32 = 8.0;
const STEPS_A_SIDE: usize = 8;

/// Whose skins are shown.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct Viewed(HeroId);

/// The look in the preview: the hero's own (`None`) or a skin.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct Previewed(Option<Skin>);

/// The screen's content, rebuilt when another hero is viewed.
#[derive(Component)]
struct SkinsRoot;

/// A hero's tab.
#[derive(Component, Debug, Clone, Copy)]
struct HeroTab(HeroId);

/// A look's card: the hero's own look or a skin.
#[derive(Component, Debug, Clone, Copy)]
struct Card(Option<Skin>);

/// A card's last line: its price, wear, or worn.
#[derive(Component, Debug, Clone, Copy)]
struct CardStatus(Option<Skin>);

/// The walking, turning hero in the preview.
#[derive(Component)]
struct Preview {
    timer: Timer,
    step: usize,
    /// The walk's frames on each side.
    per_side: usize,
}

/// The previewed look's name, tier and what pressing its card again does.
#[derive(Component)]
struct PreviewName;
#[derive(Component)]
struct PreviewTier;
#[derive(Component)]
struct PreviewHint;

/// The Scales held, and how many of the hero's skins are owned.
#[derive(Component)]
struct Balance;
#[derive(Component)]
struct OwnedCount;

/// The screen's Back button.
#[derive(Component)]
struct Back;

/// The weapon `hero` is shown holding: the one picked for them, or their
/// first.
fn weapon_of(hero: HeroId, profile: &Profile) -> WeaponId {
    if profile.selected.hero == hero { profile.selected.weapon } else { hero.starting_weapon() }
}

/// The cards for `hero`: their own look, then each skin, cheapest first.
fn cards(hero: HeroId) -> Vec<Option<Skin>> {
    let mut skins: Vec<Skin> = Skin::of(hero).collect();
    skins.sort_by_key(|skin| (skin.tier(), skin.slug()));
    std::iter::once(None).chain(skins.into_iter().map(Some)).collect()
}

/// The colour a tier's name is shown in.
fn tier_color(tier: SkinTier) -> Color {
    match tier {
        SkinTier::Rare => theme::FROST,
        SkinTier::Epic => Color::srgb_u8(0xc8, 0x92, 0xf2),
        SkinTier::Legendary => theme::XP,
    }
}

/// The name of `look` for `hero`.
fn look_name(look: Option<Skin>, lang: Lang) -> String {
    match look {
        Some(skin) => say(lang, Key::SkinName(skin)),
        None => say(lang, Key::ShopOwnLook),
    }
}

/// What `look`'s card reads on its last line for `hero`, and in what
/// colour. A look worn by a hero who isn't the one picked offers to play as
/// them.
fn status(
    look: Option<Skin>,
    hero: HeroId,
    profile: &Profile,
    unlock_all: UnlockAll,
    lang: Lang,
) -> (String, Color) {
    let wardrobe = &profile.wardrobe;
    let price = look.filter(|&skin| !wardrobe.owns_skin(skin)).map(Skin::price);
    match price {
        _ if wardrobe.skin_of(hero) == look => {
            if hero == profile.selected.hero || !playable(hero, profile, unlock_all) {
                (say(lang, Key::ShopWorn), theme::MOSS)
            } else {
                (say_with(lang, Key::SkinsPlayAs, &[&text(lang, Key::Hero(hero))]), theme::EMBER)
            }
        }
        None => (say(lang, Key::ShopWear), theme::PARCHMENT),
        Some(price) if profile.scales >= price => (say_with(lang, Key::ShopBuyFor, &[&price]), theme::XP),
        Some(price) => (say_with(lang, Key::ShopNeedScales, &[&(price - profile.scales)]), theme::MUTED),
    }
}

/// Dresses `hero` in `look`, buying it first if it isn't owned and the
/// Scales are there.
fn wear(look: Option<Skin>, hero: HeroId, profile: &mut Profile) -> Result<(), LookError> {
    let mut scales = profile.scales;
    let wardrobe = &mut profile.wardrobe;
    if let Some(skin) = look.filter(|&skin| !wardrobe.owns_skin(skin)) {
        wardrobe.buy_skin(skin, &mut scales)?;
    }
    profile.scales = scales;
    wardrobe.wear_skin(hero, look)
}

/// Whether `hero` can be played.
fn playable(hero: HeroId, profile: &Profile, unlock_all: UnlockAll) -> bool {
    unlock_all.0 || profile.owns_hero(hero)
}

/// The pick of `hero` for the camp and the next run, with the weapon they
/// are shown holding, unless they are picked already or not unlocked.
fn pick_of(hero: HeroId, profile: &Profile, unlock_all: UnlockAll) -> Option<Command> {
    let selected = profile.selected;
    (hero != selected.hero && playable(hero, profile, unlock_all)).then(|| Command::SetLoadout {
        hero,
        weapon: Some(weapon_of(hero, profile)),
        dragon: selected.dragon,
        realm: selected.realm,
    })
}

/// What pressing `look`'s card does while `previewed` is in the preview:
/// wear it, or for a look not owned preview it, then (pressed again) buy
/// and wear it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    Preview,
    Wear,
}

fn press_of(look: Option<Skin>, previewed: Option<Skin>, profile: &Profile) -> Press {
    let owned = look.is_none_or(|skin| profile.wardrobe.owns_skin(skin));
    if owned || look == previewed { Press::Wear } else { Press::Preview }
}

fn open(mut commands: Commands, profile: Res<PlayerProfile>) {
    let hero = profile.selected.hero;
    commands.insert_resource(Viewed(hero));
    commands.insert_resource(Previewed(profile.wardrobe.skin_of(hero)));
}

/// Builds the screen for the viewed hero, the first time and whenever
/// another hero's tab is pressed.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    unlock_all: Res<UnlockAll>,
    mut commands: Commands,
    viewed: Res<Viewed>,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    roots: Query<Entity, With<SkinsRoot>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !viewed.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let lang = language.0;
    let hero = viewed.0;
    let idle = hero_cycle(weapon_of(hero, &profile), false);
    let looks = cards(hero);
    // Each look standing, facing the camera.
    let stills: Vec<Handle<Image>> = looks
        .iter()
        .map(|&look| images.add(first_frame_image(&sheet_of(idle, look, &profile, hero))))
        .collect();
    let rows = looks.len().div_ceil(CARDS_PER_ROW) as u32;
    let tabs = HeroId::ALL.len() as u32;
    commands
        .spawn((
            SkinsRoot,
            DespawnOnExit(GameState::Skins),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(32),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(&fire, MENU_DIM));
            root.spawn((
                title_beside_back(),
                children![(
                    label(say(lang, Key::MenuSkins), font::TITLE, theme::EMBER),
                    TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                )],
            ));
            // Back in the top-left corner, as on every screen.
            root.spawn((
                Back,
                crate::menu::back_button(tabs + looks.len() as u32, say(lang, Key::Back), &library),
                MenuRow(1 + rows),
            ));
            // The tabs, and the hero walking in the previewed look.
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10),
                width: px(LEFT_WIDTH),
                ..default()
            })
            .with_children(|left| {
                left.spawn(Node { column_gap: px(TAB_GAP), ..default() }).with_children(|line| {
                    for (index, &each) in HeroId::ALL.iter().enumerate() {
                        let standing = hero_cycle(weapon_of(each, &profile), false);
                        let shown =
                            if each == hero { Color::WHITE } else { Color::srgba(1.0, 1.0, 1.0, 0.55) };
                        let mut tab = line.spawn((
                            HeroTab(each),
                            MenuItem { order: index as u32, adjustable: false },
                            MenuRow(0),
                            Node {
                                width: px(TAB_SIZE),
                                height: px(TAB_SIZE),
                                border: px(3).all(),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(theme::PANEL),
                            BorderColor::all(theme::PANEL_BORDER),
                            Outline::new(px(3), px(2), if each == hero { theme::EMBER } else { Color::NONE }),
                            children![tinted_sprite_image(&library, standing, TAB_SCALE, 4.0, shown)],
                        ));
                        if each == hero {
                            tab.insert(RowEntry);
                        }
                    }
                });
                left.spawn((
                    label(say(lang, Key::Hero(hero)), font::BODY, theme::PARCHMENT),
                    text_shadow(font::BODY),
                ));
                left.spawn((
                    Node {
                        width: px(PREVIEW_SIZE),
                        height: px(PREVIEW_SIZE),
                        border: px(3).all(),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(theme::PANEL.with_alpha(0.8)),
                    BorderColor::all(theme::PANEL_BORDER),
                    children![(
                        Preview {
                            timer: Timer::from_seconds(1.0 / PREVIEW_FPS, TimerMode::Repeating),
                            step: 0,
                            per_side: 1,
                        },
                        ImageNode::default(),
                        Node {
                            width: px(library.size(idle).x * PREVIEW_SCALE),
                            height: px(library.size(idle).y * PREVIEW_SCALE),
                            ..default()
                        },
                    )],
                ));
                left.spawn((PreviewName, label("", font::TITLE, theme::PARCHMENT), text_shadow(font::TITLE)));
                left.spawn(Node { column_gap: px(16), ..default() }).with_children(|line| {
                    line.spawn((PreviewTier, label("", font::SMALL, theme::MUTED)));
                    line.spawn((PreviewHint, label("", font::SMALL, theme::EMBER)));
                });
            });
            // The Scales, the cards and Back.
            root.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(CARD_GAP), ..default() })
                .with_children(|list| {
                    list.spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn((
                            Balance,
                            label(
                                say_with(lang, Key::ScalesAmount, &[&profile.scales]),
                                font::TITLE,
                                theme::XP,
                            ),
                            text_shadow(font::TITLE),
                        ));
                        top.spawn((OwnedCount, label("", font::SMALL, theme::MUTED)));
                    });
                    list.spawn(label(say(lang, Key::ShopEarnHint), font::SMALL, theme::MUTED));
                    for (row, chunk) in looks.chunks(CARDS_PER_ROW).enumerate() {
                        list.spawn(Node { column_gap: px(CARD_GAP), ..default() }).with_children(|line| {
                            for (column, &look) in chunk.iter().enumerate() {
                                let index = row * CARDS_PER_ROW + column;
                                line.spawn(card(
                                    look,
                                    tabs + index as u32,
                                    1 + row as u32,
                                    stills[index].clone(),
                                    look_name(look, lang),
                                    look.map(|skin| say(lang, Key::SkinTierName(skin.tier()))),
                                    status(look, hero, &profile, *unlock_all, lang),
                                    library.size(idle) * CARD_SCALE,
                                ));
                            }
                        });
                    }
                    list.spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|bottom| {
                        bottom.spawn((
                            label("", font::SMALL, theme::MUTED),
                            DeviceText { keyboard: Key::MenuKeys, touch: None },
                        ));
                    });
                });
        });
}

/// A look's card: the hero standing in it, its name, its tier and its
/// last line.
#[allow(clippy::too_many_arguments)]
fn card(
    look: Option<Skin>,
    order: u32,
    row: u32,
    still: Handle<Image>,
    name: String,
    tier: Option<String>,
    (line, line_color): (String, Color),
    size: Vec2,
) -> impl Bundle {
    let tier_tint = look.map_or(theme::MUTED, |skin| tier_color(skin.tier()));
    (
        Card(look),
        MenuItem { order, adjustable: false },
        MenuRow(row),
        Node {
            width: px(CARD_WIDTH),
            height: px(CARD_HEIGHT),
            padding: UiRect::axes(px(10), px(6)),
            border: px(3).all(),
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            (
                ImageNode::new(still),
                Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() },
            ),
            (
                Node { flex_direction: FlexDirection::Column, row_gap: px(4), flex_shrink: 1.0, ..default() },
                children![
                    label(name, font::BODY, theme::PARCHMENT),
                    label(tier.unwrap_or_default(), font::SMALL, tier_tint),
                    (CardStatus(look), label(line, font::SMALL, line_color)),
                ],
            ),
        ],
    )
}

/// When the screen is built, the focus goes to the viewed hero's tab, not
/// to the first tab (Tamrin's), which the menu would focus otherwise: the
/// focus ring would make Tamrin look picked beside the viewed hero.
fn focus_viewed_tab(
    tabs: Query<(Entity, &HeroTab), Added<HeroTab>>,
    viewed: Res<Viewed>,
    mut focus: ResMut<MenuFocus>,
) {
    if let Some((tab, _)) = tabs.iter().find(|(_, tab)| tab.0 == viewed.0) {
        focus.0 = Some(tab);
    }
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut pressed: MessageReader<MenuPressed>,
    unlock_all: Res<UnlockAll>,
    tabs: Query<&HeroTab>,
    cards: Query<&Card>,
    back: Query<(), With<Back>>,
    mut viewed: ResMut<Viewed>,
    mut previewed: ResMut<Previewed>,
    mut profile: ResMut<PlayerProfile>,
    mut queue: ResMut<CommandQueue>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        if back.contains(press.item) {
            screens.write(ChangeScreen(GameState::Shop));
        } else if let Ok(&HeroTab(hero)) = tabs.get(press.item) {
            if viewed.0 != hero {
                viewed.0 = hero;
                previewed.0 = profile.wardrobe.skin_of(hero);
            }
        } else if let Ok(&Card(look)) = cards.get(press.item) {
            let shown = previewed.0;
            let hero = viewed.0;
            previewed.set_if_neq(Previewed(look));
            if press_of(look, shown, &profile) == Press::Preview {
                continue;
            }
            if profile.wardrobe.skin_of(hero) != look && wear(look, hero, &mut profile.0).is_err() {
                // Short of Scales: the card says how many.
                continue;
            }
            if let Some(pick) = pick_of(hero, &profile, *unlock_all) {
                // The latest pick replaces one still waiting.
                queue.retain(|command| !matches!(command, Command::SetLoadout { .. }));
                queue.push_back(pick);
            }
        }
    }
}

/// Moving the focus onto a card (with keys or a pad) previews it.
fn follow_focus(focus: Res<MenuFocus>, cards: Query<&Card>, mut previewed: ResMut<Previewed>) {
    if focus.is_changed()
        && let Some(&Card(look)) = focus.0.and_then(|item| cards.get(item).ok())
    {
        previewed.set_if_neq(Previewed(look));
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::Shop));
    }
}

/// Puts the previewed look on the walking hero, with its name and tier.
#[allow(clippy::too_many_arguments)]
fn show_preview(
    previewed: Res<Previewed>,
    unlock_all: Res<UnlockAll>,
    viewed: Res<Viewed>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut preview: Query<(&mut ImageNode, Mut<Preview>)>,
    mut name: Query<&mut Text, (With<PreviewName>, Without<PreviewTier>, Without<PreviewHint>)>,
    mut tier: Query<
        (&mut Text, &mut TextColor),
        (With<PreviewTier>, Without<PreviewName>, Without<PreviewHint>),
    >,
    mut hint: Query<&mut Text, (With<PreviewHint>, Without<PreviewName>, Without<PreviewTier>)>,
) {
    let lang = language.0;
    let Ok((mut image, mut walker)) = preview.single_mut() else { return };
    let hero = viewed.0;
    let look = previewed.0;
    // A fresh preview (the screen just opened, or another hero's tab was
    // pressed, which builds the screen anew) starts empty: dress it at
    // once in the look previewed, the one the hero wears to begin with.
    let fresh = walker.is_added();
    if fresh || previewed.is_changed() || viewed.is_changed() || profile.is_changed() {
        let walk = hero_cycle(weapon_of(hero, &profile), true);
        let sheet = sheet_of(walk, look, &profile, hero);
        walker.per_side = sheet.frames.len() / FACINGS;
        let (strip, layout) = sheet_image(&sheet);
        let index = image.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
        *image = ImageNode::from_atlas_image(
            images.add(strip),
            TextureAtlas { layout: layouts.add(layout), index },
        );
    }
    if fresh || previewed.is_changed() || language.is_changed() || profile.is_changed() || viewed.is_changed()
    {
        if let Ok(mut text) = name.single_mut() {
            set_text(&mut text, look_name(look, lang));
        }
        if let Ok((mut text, mut colour)) = tier.single_mut() {
            let (words, tint) = match look {
                Some(skin) => (say(lang, Key::SkinTierName(skin.tier())), tier_color(skin.tier())),
                None => (String::new(), theme::MUTED),
            };
            set_text(&mut text, words);
            colour.0 = tint;
        }
        if let Ok(mut text) = hint.single_mut() {
            let unowned = look.filter(|&skin| !profile.wardrobe.owns_skin(skin));
            let words = if let Some(skin) = unowned {
                match skin.price().checked_sub(profile.scales) {
                    None | Some(0) => say(lang, Key::SkinsPressAgain),
                    Some(short) => say_with(lang, Key::ShopNeedScales, &[&short]),
                }
            } else if !playable(hero, &profile, *unlock_all) {
                say_with(
                    lang,
                    Key::SkinsHeroLocked,
                    &[&emberbound_domain::lexicon::text(lang, Key::Hero(hero))],
                )
            } else {
                String::new()
            };
            set_text(&mut text, words);
        }
    }
}

/// Sprite `id` of `hero` in `look`, in the colour they wear on it.
fn sheet_of(id: SpriteId, look: Option<Skin>, profile: &Profile, hero: HeroId) -> pixelart::SpriteSheet {
    let dye = profile.wardrobe.colour_of(hero, look);
    look_sheet(id, look.map(skin_outfit), dye.map(dye_colors))
}

/// Walks the preview, turning to the next side every few steps, round all
/// eight.
fn spin_preview(time: Res<Time>, mut preview: Query<(&mut ImageNode, &mut Preview)>) {
    for (mut image, mut walker) in &mut preview {
        if !walker.timer.tick(time.delta()).just_finished() {
            continue;
        }
        walker.step = (walker.step + 1) % (STEPS_A_SIDE * FACINGS);
        let per_side = walker.per_side.max(1);
        let (side, frame) = (walker.step / STEPS_A_SIDE, walker.step % per_side);
        if let Some(atlas) = image.texture_atlas.as_mut() {
            atlas.index = side * per_side + frame;
        }
    }
}

/// Keeps the cards' last lines, the Scales and the count up to date.
#[allow(clippy::type_complexity)]
fn refresh(
    profile: Res<PlayerProfile>,
    unlock_all: Res<UnlockAll>,
    language: Res<Language>,
    viewed: Res<Viewed>,
    mut statuses: Query<(&CardStatus, &mut Text, &mut TextColor), (Without<Balance>, Without<OwnedCount>)>,
    mut balance: Query<&mut Text, (With<Balance>, Without<OwnedCount>)>,
    mut count: Query<&mut Text, (With<OwnedCount>, Without<Balance>)>,
    added: Query<(), Added<CardStatus>>,
) {
    if !profile.is_changed() && !language.is_changed() && added.is_empty() {
        return;
    }
    let lang = language.0;
    let hero = viewed.0;
    for (card, mut line, mut colour) in &mut statuses {
        let (value, tint) = status(card.0, hero, &profile, *unlock_all, lang);
        set_text(&mut line, value);
        if colour.0 != tint {
            colour.0 = tint;
        }
    }
    for mut text in &mut balance {
        set_text(&mut text, say_with(lang, Key::ScalesAmount, &[&profile.scales]));
    }
    let skins: Vec<Skin> = Skin::of(hero).collect();
    let owned = skins.iter().filter(|&&skin| profile.wardrobe.owns_skin(skin)).count();
    for mut text in &mut count {
        set_text(&mut text, say_with(lang, Key::SkinsOwned, &[&owned, &skins.len()]));
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::profile::Loadout;

    use super::*;

    /// The screen opens with the focus on the viewed hero's tab, so only
    /// that tab looks picked, and again after another tab is pressed.
    #[test]
    fn only_the_viewed_heros_tab_is_focused() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<MenuFocus>()
            .insert_resource(Viewed(HeroId::Duelist))
            .add_systems(Update, focus_viewed_tab);
        let spawn_tabs = |app: &mut App| -> Vec<(HeroId, Entity)> {
            HeroId::ALL
                .iter()
                .enumerate()
                .map(|(order, &hero)| {
                    let tab = app
                        .world_mut()
                        .spawn((HeroTab(hero), MenuItem { order: order as u32, adjustable: false }))
                        .id();
                    (hero, tab)
                })
                .collect()
        };
        let focused = |app: &App| app.world().resource::<MenuFocus>().0;
        let tabs = spawn_tabs(&mut app);
        app.update();
        let yildra = tabs.iter().find(|(hero, _)| *hero == HeroId::Duelist).unwrap().1;
        assert_eq!(focused(&app), Some(yildra), "not Tamrin's, the first tab");
        // Pressing Taskurt's tab builds the screen anew with his tabs.
        for (_, tab) in tabs {
            app.world_mut().despawn(tab);
        }
        app.world_mut().resource_mut::<Viewed>().0 = HeroId::Bastion;
        let tabs = spawn_tabs(&mut app);
        app.update();
        let taskurt = tabs.iter().find(|(hero, _)| *hero == HeroId::Bastion).unwrap().1;
        assert_eq!(focused(&app), Some(taskurt));
    }

    /// A preview spawned as the screen builds it: empty, with its labels.
    fn spawn_preview(app: &mut App) -> Entity {
        app.world_mut().spawn((PreviewName, Text::default()));
        app.world_mut().spawn((PreviewTier, Text::default(), TextColor::default()));
        app.world_mut().spawn((PreviewHint, Text::default()));
        app.world_mut()
            .spawn((
                Preview { timer: Timer::from_seconds(1.0, TimerMode::Repeating), step: 0, per_side: 1 },
                ImageNode::default(),
            ))
            .id()
    }

    fn shown(app: &mut App, preview: Entity) -> AssetId<Image> {
        app.world().get::<ImageNode>(preview).unwrap().image.id()
    }

    /// A fresh screen, or a fresh hero tab, shows the look the hero wears
    /// at once, with its name, before any card is pressed.
    #[test]
    fn the_preview_shows_the_worn_look_without_a_press() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<PlayerProfile>()
            .init_resource::<Language>()
            .insert_resource(UnlockAll(false))
            .insert_resource(Viewed(HeroId::Duelist))
            .insert_resource(Previewed(None))
            .add_systems(Update, show_preview);
        let empty = ImageNode::default().image.id();
        let first = spawn_preview(&mut app);
        app.update();
        assert_ne!(shown(&mut app, first), empty, "the first visit shows the hero");
        // Back again later, or on another hero's tab: the screen is built
        // anew with the same hero and look, and must not stay empty.
        app.update();
        app.world_mut().despawn(first);
        let again = spawn_preview(&mut app);
        app.update();
        assert_ne!(shown(&mut app, again), empty, "a rebuilt screen shows the hero");
        let mut names = app.world_mut().query_filtered::<&Text, With<PreviewName>>();
        assert!(names.iter(app.world()).any(|text| text.0 == "OWN LOOK"), "the look is named");
        // Yildra is locked in a new game: the preview says what it takes.
        let mut hints = app.world_mut().query_filtered::<&Text, With<PreviewHint>>();
        assert!(hints.iter(app.world()).any(|text| text.0.starts_with("UNLOCK ")), "locked");
    }

    #[test]
    fn every_hero_has_their_own_look_and_skins_cheapest_first() {
        for &hero in HeroId::ALL {
            let looks = cards(hero);
            assert_eq!(looks[0], None, "{hero:?}: the own look first");
            assert!(looks.len() >= 3, "{hero:?}");
            let tiers: Vec<SkinTier> = looks[1..].iter().map(|look| look.unwrap().tier()).collect();
            assert!(tiers.is_sorted(), "{hero:?}: {tiers:?}");
            // Every card fits two rows beside the preview.
            assert!(looks.len().div_ceil(CARDS_PER_ROW) <= 2, "{hero:?}");
        }
    }

    #[test]
    fn a_look_not_owned_is_previewed_then_bought_and_one_owned_worn_at_once() {
        let lang = Lang::En;
        let mut profile = Profile { scales: 100, ..Profile::default() };
        let hero = HeroId::Ranger;
        let skin = Some(Skin::Snowveil);
        profile.unlocked_heroes.insert(hero);
        profile.selected = Loadout { hero, weapon: hero.starting_weapon(), ..profile.selected };
        assert_eq!(press_of(skin, None, &profile), Press::Preview);
        assert_eq!(press_of(skin, skin, &profile), Press::Wear);
        assert_eq!(press_of(None, skin, &profile), Press::Wear);
        assert_eq!(status(None, hero, &profile, UnlockAll(false), lang).0, "WORN");
        assert_eq!(status(skin, hero, &profile, UnlockAll(false), lang).0, "BUY: 60 SCALES");
        wear(skin, hero, &mut profile).unwrap();
        assert_eq!(profile.scales, 40);
        assert_eq!(profile.wardrobe.skin_of(hero), skin);
        assert_eq!(status(skin, hero, &profile, UnlockAll(false), lang).0, "WORN");
        assert_eq!(press_of(skin, None, &profile), Press::Wear, "owned: no second press");
        // Another hero's skin is worn by them, not by the selected hero.
        assert_eq!(
            wear(Some(Skin::StormKam), HeroId::Emberseer, &mut profile),
            Err(LookError::NotEnoughScales)
        );
        assert_eq!(profile.scales, 40, "nothing spent");
        // Back to the own look is free, and the skin stays owned.
        wear(None, hero, &mut profile).unwrap();
        assert_eq!(status(skin, hero, &profile, UnlockAll(false), lang).0, "WEAR");
    }

    /// Presses `hero`'s card for `skin` once on a fresh screen.
    fn press_card(profile: Profile, hero: HeroId, skin: Skin) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<MenuPressed>()
            .add_message::<ChangeScreen>()
            .init_resource::<CommandQueue>()
            .insert_resource(PlayerProfile(profile))
            .insert_resource(UnlockAll(false))
            .insert_resource(Viewed(hero))
            .insert_resource(Previewed(None))
            .add_systems(Update, choose);
        let item = app.world_mut().spawn(Card(Some(skin))).id();
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        app
    }

    /// Wearing another hero's skin picks that hero, so the camp shows it.
    #[test]
    fn wearing_a_skin_picks_its_hero() {
        let (hero, skin) = (HeroId::Ranger, Skin::Snowveil);
        let mut profile = Profile::default();
        profile.unlocked_heroes.insert(hero);
        profile.wardrobe.skins.insert(skin);
        let app = press_card(profile.clone(), hero, skin);
        assert_eq!(app.world().resource::<PlayerProfile>().wardrobe.skin_of(hero), Some(skin));
        let queue: Vec<_> = app.world().resource::<CommandQueue>().iter().cloned().collect();
        assert!(
            matches!(queue[..], [Command::SetLoadout { hero: HeroId::Ranger, weapon: Some(weapon), .. }]
                if weapon == hero.starting_weapon()),
            "{queue:?}"
        );
        // Worn already by a hero not picked: the card offers to play as them.
        profile.wardrobe.wear_skin(hero, Some(skin)).unwrap();
        assert_eq!(status(Some(skin), hero, &profile, UnlockAll(false), Lang::En).0, "PLAY AS TOZGUN");
        assert_eq!(press_card(profile.clone(), hero, skin).world().resource::<CommandQueue>().len(), 1);
        // Picked already: nothing to pick.
        profile.selected = Loadout { hero, weapon: hero.starting_weapon(), ..profile.selected };
        assert!(press_card(profile, hero, skin).world().resource::<CommandQueue>().is_empty());
    }

    /// A hero not unlocked wears the skin for later, and isn't picked.
    #[test]
    fn a_locked_heros_skin_is_worn_but_doesnt_pick_them() {
        let (hero, skin) = (HeroId::Ranger, Skin::Snowveil);
        let mut profile = Profile::default();
        profile.wardrobe.skins.insert(skin);
        let app = press_card(profile, hero, skin);
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!(profile.wardrobe.skin_of(hero), Some(skin));
        assert!(app.world().resource::<CommandQueue>().is_empty());
        // Worn, with nothing to play: the preview says what it takes.
        assert_eq!(status(Some(skin), hero, profile, UnlockAll(false), Lang::En).0, "WORN");
    }

    #[test]
    fn the_preview_turns_round_every_side() {
        // Eight steps a side, eight sides, at eight frames a second: a full
        // turn in eight seconds.
        assert_eq!(STEPS_A_SIDE * FACINGS, 64);
        const { assert!(PREVIEW_SCALE * 16.0 < PREVIEW_SIZE) };
        // Fits a 1280-wide screen.
        const { assert!(2.0 * CARD_WIDTH + CARD_GAP + LEFT_WIDTH + 32.0 <= 1240.0) };
    }
}
