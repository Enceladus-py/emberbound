//! The Forge, reached from the main menu: the skill tree grown between runs
//! (#423; `emberbound_domain::forge`).
//!
//! The wallet sits top right, and under it the button that buys the next
//! Forge point (#435). Beside the title, a tab for each of the three builds
//! (the one pressed becomes the build runs start with, for free), and under
//! the tabs the points the build has left: every build spends the same ones.
//! The middle of the screen is the tree: its nodes where `forge.ron` puts
//! them, joined by their links ([`tree`] draws them).
//! Drag to pan, the +/- buttons to zoom; nodes stay at least 44 pixels
//! across at the first zoom, also on a phone. Pressing a node picks it for
//! the sheet along the bottom: its name, what it does, what it changes in
//! the selected hero's starting stats, and a button that takes it for its
//! points, or gives it back (or says why not). The sheet's corner holds
//! Reset, which asks for a second press and then empties the build. Gold an
//! old save's Forge gave back is told once in a line under the points.
//! Back, or the back input, returns to the main menu.

mod tree;

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, HeroState, Language, MenuInput, PlayerProfile, SpriteLibrary, Tuning,
};
use emberbound_domain::boons::Stat;
use emberbound_domain::forge::{BUILD_SLOTS, Branch, ForgeBuild, ForgeNode, NodeKind};
use emberbound_domain::lexicon::{Key, Lang, effect_line, stat_value, text, upper};
use emberbound_domain::profile::Profile;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{FocusRing, MenuFocus, MenuItem, MenuPressed, MenuRow, back_button};
use crate::theme::{self, font};
use crate::widgets::{label, panel, say, say_with, set_text, text_shadow, title_beside_back};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Forge), spawn_forge)
        .add_systems(
            OnExit(GameState::Forge),
            |mut commands: Commands, mut profile: ResMut<PlayerProfile>| {
                commands.remove_resource::<View>();
                // An old save's gold is told once.
                if profile.forge.refunded > 0 {
                    profile.forge.refunded = 0;
                }
            },
        )
        .add_systems(
            Update,
            (
                choose,
                zoom_by_wheel,
                go_back,
                follow_focus,
                seek,
                place_tree,
                tree::place,
                refresh,
                repaint,
                paint_buttons,
                tree::light,
                show_frame,
                drop_hint,
            )
                .chain()
                .run_if(in_state(GameState::Forge)),
        )
        .add_observer(pan_by_drag);
}

/// Logical pixels between neighbouring nodes at zoom 1.
const SPACING: f32 = 84.0;
/// A small node's side in logical pixels at zoom 1 (a thumb's 44 and more).
const NODE_SIZE: f32 = 48.0;
const ZOOMS: [f32; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];
/// The zoom the screen opens at (its index in [`ZOOMS`]).
const FIRST_ZOOM: usize = 2;
/// The sheet along the bottom, in design pixels.
const SHEET_HEIGHT: f32 = 156.0;
/// How far down its area the tree's middle sits.
const ANCHOR_DOWN: f32 = 0.57;
/// What a node panned to keeps clear of, in design pixels: the title, the
/// tabs and the points above, the zoom buttons at the side, the sheet below.
const CLEAR_ABOVE: f32 = 116.0;
const CLEAR_BESIDE: f32 = 100.0;
const CLEAR_BELOW: f32 = 12.0;
/// The picked node's medallion on it.
const SHEET_ART: f32 = 120.0;

/// Where the tree is looked at: the pan in logical pixels and the zoom.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
struct View {
    pan: Vec2,
    zoom: usize,
    /// The node on the sheet.
    picked: ForgeNode,
    /// Reset was pressed once: the next press resets.
    reset_armed: bool,
    /// The node to pan to once the tree is laid out.
    seek: Option<ForgeNode>,
    /// The player dragged the tree.
    dragged: bool,
}

impl Default for View {
    fn default() -> Self {
        View {
            pan: Vec2::ZERO,
            zoom: FIRST_ZOOM,
            picked: ForgeNode::Start,
            reset_armed: false,
            seek: None,
            dragged: false,
        }
    }
}

/// What a button on the screen does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Tab(usize),
    Node(ForgeNode),
    ZoomIn,
    ZoomOut,
    /// Buys the next point.
    Point,
    /// Takes the picked node, or gives it back.
    Take,
    Reset,
    Back,
}

/// The tree's area, which takes drags.
#[derive(Component)]
struct Canvas;

/// The zero-size anchor the tree is drawn round, at the area's centre.
#[derive(Component)]
struct Anchor;

#[derive(Component)]
struct Wallet;

/// A build tab's caption.
#[derive(Component)]
struct TabCaption(usize);

/// The lines that follow the build: the picked node's name, what it does,
/// the button captions and the points left.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum SheetText {
    Name,
    Lines,
    Take,
    Reset,
    Points,
    Price,
}

/// A layer of the picked node's medallion on the sheet.
#[derive(Component, Debug, Clone, Copy)]
struct SheetPart(tree::Part);

/// The frame round the focused node, shown only while it has the focus.
#[derive(Component)]
struct FocusFrame;

/// The see-through strip the build tabs stand on.
#[derive(Component)]
struct TabStrip;

/// How to move the tree; gone once the player has.
#[derive(Component)]
struct Hint;

/// The line telling of an old save's gold given back.
#[derive(Component)]
struct RefundNote;

fn branch_color(branch: Branch) -> Color {
    match branch {
        Branch::Start => theme::PARCHMENT,
        Branch::Blade => theme::FLAME,
        Branch::Hearth => theme::MOSS,
        Branch::Ember => theme::XP,
        Branch::Bridge => theme::FROST,
    }
}

/// A node's side in logical pixels at `zoom`.
fn node_size(kind: NodeKind, zoom: f32) -> f32 {
    let factor = match kind {
        NodeKind::Small => 1.0,
        NodeKind::Notable | NodeKind::Start => 1.2,
        NodeKind::Keystone => 1.4,
    };
    NODE_SIZE * factor * zoom
}

fn spawn_forge(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
) {
    let lang = language.0;
    // Opens on the first node to take next, so the sheet has something to say.
    let build = profile.forge.active();
    let next = tuning.forge.nodes.iter().map(|spec| spec.node);
    let next =
        next.into_iter().find(|&node| tree::standing(node, build, &tuning.forge) == tree::Standing::Open);
    let picked = next.unwrap_or(ForgeNode::Start);
    commands.insert_resource(View { picked, seek: Some(picked), ..default() });
    // The node on the sheet has the focus too, once it is spawned.
    let mut focused = None;
    commands
        .spawn((
            DespawnOnExit(GameState::Forge),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(&fire, MENU_DIM));
            // The tree, under everything else.
            root.spawn((
                Canvas,
                Pickable::default(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: px(0),
                    bottom: px(SHEET_HEIGHT),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|canvas| {
                canvas
                    .spawn((
                        Anchor,
                        Pickable::IGNORE,
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(50),
                            top: percent(ANCHOR_DOWN * 100.0),
                            width: px(0),
                            height: px(0),
                            ..default()
                        },
                    ))
                    .with_children(|anchor| {
                        tree::spawn_ground(anchor, &library, &tuning.forge);
                        for (index, spec) in tuning.forge.nodes.iter().enumerate() {
                            let mut ring = None;
                            let mut button = anchor.spawn((
                                Item::Node(spec.node),
                                MenuItem { order: 10 + index as u32, adjustable: false },
                                MenuRow(1),
                                Node { position_type: PositionType::Absolute, ..default() },
                            ));
                            button.with_children(|button| {
                                tree::spawn_medallion(button, &library, spec.node, spec.kind);
                                // The keyboard's focus, round the medallion.
                                ring = Some(
                                    button
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(-6),
                                                right: px(-6),
                                                top: px(-6),
                                                bottom: px(-6),
                                                border: px(2).all(),
                                                border_radius: BorderRadius::all(px(8)),
                                                ..default()
                                            },
                                            Pickable::IGNORE,
                                            FocusFrame,
                                        ))
                                        .id(),
                                );
                            });
                            if let Some(ring) = ring {
                                button.insert(FocusRing(ring));
                            }
                            if spec.node == picked {
                                focused = Some(button.id());
                            }
                        }
                        tree::spawn_banners(anchor);
                    });
            });
            root.spawn((
                label(say(lang, Key::MenuForge), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn((Item::Back, back_button(99, say(lang, Key::Back), &library)));
            root.spawn((
                crate::notch::Edge::Right(24.0),
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    Wallet,
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                )],
            ));
            // The build tabs, the points and the refund note under them.
            // The strip spans the screen, over Back and the tree: only its
            // tabs take the pointer.
            root.spawn((
                TabStrip,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(14),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6),
                    ..default()
                },
            ))
            .with_children(|top| {
                top.spawn((TabStrip, Pickable::IGNORE, Node { column_gap: px(10), ..default() }))
                    .with_children(|tabs| {
                        for slot in 0..BUILD_SLOTS {
                            tabs.spawn((
                                Item::Tab(slot),
                                MenuItem { order: slot as u32, adjustable: false },
                                MenuRow(0),
                                Node {
                                    min_width: px(150),
                                    padding: UiRect::axes(px(16), px(8)),
                                    border: px(3).all(),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(theme::PANEL),
                                BorderColor::all(theme::PANEL_BORDER),
                                children![(
                                    TabCaption(slot),
                                    label(
                                        say_with(lang, Key::ForgeBuildTab, &[&(slot + 1)]),
                                        font::BODY,
                                        theme::PARCHMENT
                                    )
                                )],
                            ));
                        }
                    });
                top.spawn((SheetText::Points, label("", font::BODY, theme::XP), text_shadow(font::BODY)));
                let note = if profile.forge.refunded > 0 {
                    say_with(lang, Key::ForgeRefunded, &[&profile.forge.refunded])
                } else {
                    String::new()
                };
                top.spawn((RefundNote, label(note, font::SMALL, theme::XP), text_shadow(font::SMALL)));
            });
            // The next point, under the gold it costs.
            root.spawn((
                Item::Point,
                MenuItem { order: 5, adjustable: false },
                MenuRow(0),
                crate::notch::Edge::Right(24.0),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(68),
                    right: px(24),
                    min_width: px(150),
                    min_height: px(56),
                    padding: UiRect::axes(px(16), px(8)),
                    border: px(3).all(),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::PANEL_BORDER),
                children![(SheetText::Price, label("", font::BODY, theme::PARCHMENT))],
            ));
            // Zoom, on the right.
            root.spawn((
                crate::notch::Edge::Right(24.0),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(24),
                    top: px(144),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                },
            ))
            .with_children(|zoom| {
                for (item, caption, order) in [(Item::ZoomIn, "+", 50), (Item::ZoomOut, "-", 51)] {
                    zoom.spawn((
                        item,
                        MenuItem { order, adjustable: false },
                        Node {
                            width: px(56),
                            height: px(56),
                            border: px(3).all(),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::PANEL_BORDER),
                        children![label(caption, font::TITLE, theme::PARCHMENT)],
                    ));
                }
            });
            // The sheet along the bottom.
            root.spawn(panel(Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(0),
                height: px(SHEET_HEIGHT),
                padding: UiRect::axes(px(24), px(10)),
                column_gap: px(20),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            }))
            .with_children(|sheet| {
                sheet
                    .spawn(Node {
                        width: px(SHEET_ART),
                        height: px(SHEET_ART),
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|medallion| {
                        for (part, side) in
                            [(tree::Part::Stone, 40.0), (tree::Part::Rim, 40.0), (tree::Part::Picture, 16.0)]
                        {
                            let side = SHEET_ART * side / 40.0;
                            let corner = (SHEET_ART - side) * 0.5;
                            medallion
                                .spawn((
                                    SheetPart(part),
                                    tree::layer(&library, part.sprite(), 0, Color::WHITE),
                                ))
                                .insert(Node {
                                    position_type: PositionType::Absolute,
                                    left: px(corner),
                                    top: px(corner),
                                    width: px(side),
                                    height: px(side),
                                    ..default()
                                });
                        }
                    });
                sheet
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        flex_shrink: 1.0,
                        // Takes the room between the picture and the buttons.
                        flex_grow: 1.0,
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn((SheetText::Name, label("", font::BODY, theme::EMBER)));
                        words.spawn((SheetText::Lines, label("", font::SMALL, theme::PARCHMENT)));
                    });
                sheet
                    .spawn(Node { column_gap: px(12), align_items: AlignItems::Center, ..default() })
                    .with_children(|buttons| {
                        for (item, text, order) in
                            [(Item::Take, SheetText::Take, 60), (Item::Reset, SheetText::Reset, 61)]
                        {
                            buttons.spawn((
                                item,
                                MenuItem { order, adjustable: false },
                                MenuRow(2),
                                Node {
                                    min_width: px(150),
                                    min_height: px(56),
                                    padding: UiRect::axes(px(16), px(8)),
                                    border: px(3).all(),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(theme::PANEL),
                                BorderColor::all(theme::PANEL_BORDER),
                                children![(text, label("", font::BODY, theme::PARCHMENT))],
                            ));
                        }
                    });
            });
            root.spawn((
                Hint,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(SHEET_HEIGHT + 8.0),
                    left: px(16),
                    padding: UiRect::axes(px(8), px(4)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(theme::NIGHT.with_alpha(0.8)),
                children![(
                    label(say(lang, Key::ForgeHint), font::SMALL, theme::MUTED),
                    text_shadow(font::SMALL)
                )],
            ));
        });
    if focused.is_some() {
        commands.insert_resource(MenuFocus(focused));
    }
}

/// Drags on the tree pan it: on the canvas or a node, once a drag (where
/// it began, though it bubbles up to the canvas too). Drags on the
/// buttons over it pan nothing.
fn pan_by_drag(
    drag: On<PointerDrag>,
    parts: Query<(), Or<(With<Canvas>, With<Item>)>>,
    items: Query<&Item>,
    view: Option<ResMut<View>>,
) {
    let Some(mut view) = view else { return };
    let target = drag.event_target();
    let on_tree =
        parts.contains(target) && items.get(target).ok().is_none_or(|item| matches!(item, Item::Node(_)));
    // Window pixels, as the view's pan.
    if on_tree && target == drag.original_event_target() {
        view.pan += drag.delta;
        view.dragged = true;
    }
}

/// How far a trackpad scrolls, in pixels, for a wheel's notch.
const PIXELS_A_NOTCH: f32 = 60.0;

/// The mouse wheel zooms, a notch a step; a trackpad's many small scrolls add
/// up to one.
fn zoom_by_wheel(
    wheel: Option<MessageReader<MouseWheel>>,
    view: Option<ResMut<View>>,
    mut turned: Local<f32>,
) {
    let (Some(mut wheel), Some(mut view)) = (wheel, view) else { return };
    for event in wheel.read() {
        *turned += match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / PIXELS_A_NOTCH,
        };
    }
    if turned.abs() >= 1.0 {
        let zoom = view.zoom as i32 + turned.signum() as i32;
        view.zoom = zoom.clamp(0, ZOOMS.len() as i32 - 1) as usize;
        *turned = 0.0;
    }
}

/// Puts the hint away once the tree has been moved.
fn drop_hint(view: Option<Res<View>>, mut hints: Query<&mut Visibility, With<Hint>>) {
    let moved = view.is_some_and(|view| view.dragged || view.zoom != FIRST_ZOOM);
    if moved {
        for mut visibility in &mut hints {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Puts out what [`paint_buttons`] lit when the build, the gold or the picked
/// node changes.
fn repaint(
    profile: Res<PlayerProfile>,
    view: Option<Res<View>>,
    mut buttons: Query<(&Item, &mut BackgroundColor, &mut BorderColor)>,
) {
    if !profile.is_changed() && !view.is_some_and(|view| view.is_changed()) {
        return;
    }
    for (item, mut fill, mut border) in &mut buttons {
        if matches!(item, Item::Tab(_) | Item::Take | Item::Point) {
            fill.set_if_neq(BackgroundColor(theme::PANEL));
            border.set_if_neq(BorderColor::all(theme::PANEL_BORDER));
        }
    }
}

/// Lights the active build's tab, the picked node's button while it can be
/// taken, and the next point while the wallet holds its price. Each frame, as the menus repaint their buttons when the focus moves.
fn paint_buttons(
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    view: Option<Res<View>>,
    mut buttons: Query<(&Item, &mut BackgroundColor, &mut BorderColor)>,
) {
    let Some(view) = view else { return };
    for (item, mut fill, mut border) in &mut buttons {
        let lit = match *item {
            Item::Tab(slot) if slot == profile.forge.active_slot() => theme::EMBER,
            Item::Take if can_take(view.picked, &profile, &tuning) => theme::XP,
            Item::Point if can_buy_point(&profile, &tuning) => theme::XP,
            _ => continue,
        };
        fill.set_if_neq(BackgroundColor(theme::PANEL_FOCUS));
        border.set_if_neq(BorderColor::all(lit));
    }
}

/// What taking `node` changes in the selected hero's starting stats: one
/// line per stat its effects touch.
fn preview(node: ForgeNode, profile: &Profile, tuning: &Tuning, lang: Lang) -> Vec<String> {
    let selected = profile.selected;
    let stats_with = |build: &ForgeBuild| {
        let mut hero = HeroState::new(tuning, selected.hero, selected.weapon);
        hero.equip(tuning, profile.equipped);
        build.strengthen(&tuning.forge, &mut hero.stats);
        hero.stats
    };
    let now = profile.forge.active();
    let mut then = now.clone();
    then.nodes.insert(node);
    let (before, after) = (stats_with(now), stats_with(&then));
    let mut stats: Vec<Stat> = Vec::new();
    for effect in &tuning.forge.spec(node).effects {
        if !stats.contains(&effect.stat) {
            stats.push(effect.stat);
        }
    }
    stats
        .into_iter()
        .map(|stat| {
            say_with(
                lang,
                Key::StatChange,
                &[
                    &text(lang, Key::StatName(stat)),
                    &stat_value(lang, stat, stat.get(&before)),
                    &stat_value(lang, stat, stat.get(&after)),
                ],
            )
        })
        .collect()
}

/// The sheet's lines for `node`: what it does, and what it would change.
fn sheet_lines(node: ForgeNode, profile: &Profile, tuning: &Tuning, lang: Lang) -> String {
    let spec = tuning.forge.spec(node);
    if spec.kind == NodeKind::Start {
        return say(lang, Key::ForgeStartLine);
    }
    let mut lines: Vec<String> =
        spec.effects.iter().map(|effect| upper(lang, &effect_line(lang, effect))).collect();
    if spec.gold_percent > 0 {
        lines.push(say_with(lang, Key::ForgeGoldShare, &[&spec.gold_percent]));
    }
    if !profile.forge.active().owns(node) {
        lines.extend(preview(node, profile, tuning, lang));
    }
    lines.join("\n")
}

/// Shows the frame round the focused node alone: the rest have no box.
fn show_frame(
    focus: Option<Res<MenuFocus>>,
    items: Query<&FocusRing>,
    mut frames: Query<(Entity, &mut Visibility), With<FocusFrame>>,
) {
    let framed = focus.and_then(|focus| items.get(focus.0?).ok().map(|ring| ring.0));
    for (frame, mut visibility) in &mut frames {
        let shown = framed == Some(frame);
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The caption and colour of the button that takes `node` or gives it back.
fn take_caption(node: ForgeNode, profile: &Profile, tuning: &Tuning, lang: Lang) -> (String, Color) {
    let (build, table) = (profile.forge.active(), &tuning.forge);
    let cost = table.cost(node);
    if node == ForgeNode::Start {
        (say(lang, Key::ForgeOwned), theme::MOSS)
    } else if build.can_give_back(node, table) {
        (say_with(lang, Key::ForgeGiveBack, &[&cost]), theme::PARCHMENT)
    } else if build.owns(node) {
        (say(lang, Key::ForgeHeld), theme::MOSS)
    } else if !build.can_reach(node, table) {
        (say(lang, Key::ForgeNotLinked), theme::MUTED)
    } else if can_take(node, profile, tuning) {
        (say_with(lang, Key::ForgeTake, &[&cost]), theme::XP)
    } else {
        (say_with(lang, Key::ForgeNeeds, &[&cost]), theme::MUTED)
    }
}

/// Whether `node` can be taken right now.
fn can_take(node: ForgeNode, profile: &Profile, tuning: &Tuning) -> bool {
    let table = &tuning.forge;
    tree::standing(node, profile.forge.active(), table) == tree::Standing::Open
        && profile.forge.free_points(table) >= table.cost(node)
}

/// Whether the wallet holds the next point's price.
fn can_buy_point(profile: &Profile, tuning: &Tuning) -> bool {
    tuning.forge.point_price(profile.forge.points).is_some_and(|price| profile.gold >= price)
}

/// The caption and colour of the button that buys the next point.
fn point_caption(profile: &Profile, tuning: &Tuning, lang: Lang) -> (String, Color) {
    match tuning.forge.point_price(profile.forge.points) {
        None => (say_with(lang, Key::ForgeAllPoints, &[&profile.forge.points]), theme::MOSS),
        Some(price) => {
            let color = if profile.gold >= price { theme::XP } else { theme::MUTED };
            (say_with(lang, Key::ForgeBuyPoint, &[&price]), color)
        }
    }
}

/// The Reset button's caption: it asks again after one press.
fn reset_caption(armed: bool, profile: &Profile, lang: Lang) -> (String, Color) {
    if armed {
        (say(lang, Key::ForgeResetConfirm), theme::HEALTH)
    } else if profile.forge.active().nodes.is_empty() {
        (say(lang, Key::ForgeReset), theme::MUTED)
    } else {
        (say(lang, Key::ForgeReset), theme::PARCHMENT)
    }
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    tuning: Res<Tuning>,
    view: Option<ResMut<View>>,
    mut profile: ResMut<PlayerProfile>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let Some(mut view) = view else { return };
    for press in pressed.read() {
        let Ok(&item) = items.get(press.item) else { continue };
        let armed = std::mem::take(&mut view.reset_armed);
        match item {
            Item::Back => _ = screens.write(ChangeScreen(GameState::MainMenu)),
            Item::Tab(slot) => _ = profile.forge.select(slot),
            Item::Node(node) => view.picked = node,
            Item::ZoomIn => view.zoom = (view.zoom + 1).min(ZOOMS.len() - 1),
            Item::ZoomOut => view.zoom = view.zoom.saturating_sub(1),
            // Short of gold or points, not linked, or others hang on it:
            // nothing happens; the button says why.
            Item::Point => _ = profile.buy_forge_point(&tuning.forge),
            Item::Take if profile.forge.active().owns(view.picked) => {
                profile.forge.give_back(view.picked, &tuning.forge);
            }
            Item::Take => _ = profile.forge.take(view.picked, &tuning.forge),
            Item::Reset if armed => profile.forge.reset(),
            Item::Reset => view.reset_armed = !profile.forge.active().nodes.is_empty(),
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// The view goes along when the keys move the focus to a node. A node the
/// mouse hovers is in view already.
fn follow_focus(
    intent: Res<MenuInput>,
    focus: Option<Res<MenuFocus>>,
    items: Query<&Item>,
    view: Option<ResMut<View>>,
    mut steering: Local<u8>,
) {
    // The focus moves this frame or the next: the menu's own systems run
    // before or after these.
    *steering = if intent.navigate == IVec2::ZERO { steering.saturating_sub(1) } else { 2 };
    let (Some(focus), Some(mut view)) = (focus, view) else { return };
    if *steering == 0 || !focus.is_changed() {
        return;
    }
    if let Some(&Item::Node(node)) = focus.0.and_then(|entity| items.get(entity).ok()) {
        view.seek = Some(node);
    }
}

/// The pan, from `pan`, that brings a node `offset` from the tree's middle
/// and `side` across into sight in an area of `size`, moving no more than it
/// must. All in window pixels, `scale` of them to a design pixel.
fn pan_into_sight(pan: Vec2, offset: Vec2, side: f32, size: Vec2, scale: f32) -> Vec2 {
    let at = size * Vec2::new(0.5, ANCHOR_DOWN) + offset + pan;
    let half = Vec2::splat(side / 2.0);
    let first = Vec2::new(CLEAR_BESIDE, CLEAR_ABOVE) * scale + half;
    let last = size - Vec2::new(CLEAR_BESIDE, CLEAR_BELOW) * scale - half;
    // An area too small for all that shows the node in its middle.
    let (first, last) = (first.min((first + last) / 2.0), last.max((first + last) / 2.0));
    pan + at.clamp(first, last) - at
}

/// Pans to the node sought, once the tree's area has its size.
fn seek(
    view: Option<ResMut<View>>,
    scale: Option<Res<UiScale>>,
    tuning: Res<Tuning>,
    canvas: Query<&ComputedNode, With<Canvas>>,
) {
    let (Some(mut view), Ok(canvas)) = (view, canvas.single()) else { return };
    let Some(node) = view.seek else { return };
    let scale = scale.map_or(1.0, |scale| scale.0).max(0.01);
    let size = canvas.size() * canvas.inverse_scale_factor() * scale;
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let spec = tuning.forge.spec(node);
    let zoom = ZOOMS[view.zoom];
    let offset = Vec2::new(spec.at.0, -spec.at.1) * SPACING * zoom;
    view.pan = pan_into_sight(view.pan, offset, node_size(spec.kind, zoom), size, scale);
    view.seek = None;
}

/// Lays the tree out for the view: every node where the pan and
/// zoom put them, in logical pixels made UI pixels (so the nodes stay
/// thumb-sized on a phone).
fn place_tree(
    view: Option<Res<View>>,
    scale: Option<Res<UiScale>>,
    tuning: Res<Tuning>,
    mut nodes: Query<(&Item, &mut Node)>,
) {
    let Some(view) = view else { return };
    let ui = 1.0 / scale.map_or(1.0, |scale| scale.0).max(0.01);
    let zoom = ZOOMS[view.zoom];
    let at = |node: ForgeNode| {
        let (x, y) = tuning.forge.spec(node).at;
        (Vec2::new(x, -y) * SPACING * zoom + view.pan) * ui
    };
    for (item, mut node) in &mut nodes {
        let Item::Node(id) = *item else { continue };
        let side = node_size(tuning.forge.spec(id).kind, zoom) * ui;
        let centre = at(id);
        let wanted = (px(centre.x - side / 2.0), px(centre.y - side / 2.0), px(side));
        if (node.left, node.top, node.width) != wanted {
            (node.left, node.top, node.width, node.height) = (wanted.0, wanted.1, wanted.2, wanted.2);
        }
    }
}

type Texts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        Option<&'static SheetText>,
        Option<&'static TabCaption>,
        Has<Wallet>,
    ),
    Or<(With<SheetText>, With<TabCaption>, With<Wallet>)>,
>;

/// Colours the nodes, links and tabs by the active build, and fills in the
/// sheet and the wallet.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn refresh(
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    view: Option<Res<View>>,
    mut texts: Texts,
    mut medallion: Query<(&SheetPart, &mut ImageNode)>,
) {
    let Some(view) = view else { return };
    if !profile.is_changed() && !language.is_changed() && !view.is_changed() {
        return;
    }
    let lang = language.0;
    let (picked, kind) = (view.picked, tuning.forge.spec(view.picked).kind);
    let had = tree::standing(picked, profile.forge.active(), &tuning.forge) != tree::Standing::Shut;
    for (&SheetPart(part), mut image) in &mut medallion {
        if let Some(atlas) = image.texture_atlas.as_mut() {
            atlas.index = tree::frame(picked, kind, part, had);
        }
        if part == tree::Part::Rim {
            image.color = branch_color(picked.branch());
        }
    }
    for (mut text, mut color, sheet, tab, wallet) in &mut texts {
        let (value, tint) = match (sheet, tab) {
            (Some(SheetText::Name), _) => {
                (say(lang, Key::ForgeNodeName(view.picked)), branch_color(view.picked.branch()))
            }
            (Some(SheetText::Lines), _) => {
                (sheet_lines(view.picked, &profile, &tuning, lang), theme::PARCHMENT)
            }
            (Some(SheetText::Take), _) => take_caption(view.picked, &profile, &tuning, lang),
            (Some(SheetText::Price), _) => point_caption(&profile, &tuning, lang),
            (Some(SheetText::Points), _) => {
                let free = profile.forge.free_points(&tuning.forge);
                let color = if free > 0 { theme::XP } else { theme::PARCHMENT };
                (say_with(lang, Key::ForgePoints, &[&free, &profile.forge.points]), color)
            }
            (Some(SheetText::Reset), _) => reset_caption(view.reset_armed, &profile, lang),
            (None, Some(&TabCaption(slot))) => {
                let active = slot == profile.forge.active_slot();
                (
                    say_with(lang, Key::ForgeBuildTab, &[&(slot + 1)]),
                    if active { theme::EMBER } else { theme::PARCHMENT },
                )
            }
            _ if wallet => (say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP),
            _ => continue,
        };
        set_text(&mut text, value);
        if color.0 != tint {
            color.0 = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    /// The screen on its own, opened with `gold` in the wallet.
    fn app(gold: u64) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
        app.world_mut().resource_mut::<PlayerProfile>().gold = gold;
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Forge);
        app.update();
        app
    }

    fn press(app: &mut App, wanted: Item) {
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let item = items.iter(app.world()).find(|(_, item)| **item == wanted).map(|(entity, _)| entity);
        app.world_mut().write_message(MenuPressed { item: item.unwrap(), step: 1 });
        app.update();
    }

    fn sheet(app: &mut App, part: SheetText) -> String {
        let mut texts = app.world_mut().query::<(&SheetText, &Text)>();
        texts.iter(app.world()).find(|(text, _)| **text == part).unwrap().1.0.clone()
    }

    fn profile(app: &App) -> Profile {
        app.world().resource::<PlayerProfile>().0.clone()
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn every_node_has_a_button_and_every_link_a_line() {
        let mut app = app(0);
        let tuning = Tuning::default();
        let mut items = app.world_mut().query::<&Item>();
        let nodes = items.iter(app.world()).filter(|item| matches!(item, Item::Node(_))).count();
        assert_eq!(nodes, ForgeNode::ALL.len());
        let mut links = app.world_mut().query::<&tree::Link>();
        let drawn = links.iter(app.world()).count();
        assert_eq!(drawn, tuning.forge.nodes.iter().map(|spec| spec.links.len()).sum::<usize>());
    }

    #[test]
    fn a_point_is_bought_and_a_picked_node_taken_and_given_back() {
        let price = Tuning::default().forge.point_price(0).unwrap();
        let mut app = app(price);
        press(&mut app, Item::Node(ForgeNode::HearthVigor));
        assert_eq!(sheet(&mut app, SheetText::Name), "VIGOR");
        assert!(sheet(&mut app, SheetText::Lines).contains("MAX HEALTH: 100 > 106"), "the preview");
        assert_eq!(sheet(&mut app, SheetText::Take), "NEEDS 1 FREE PT");
        assert_eq!(sheet(&mut app, SheetText::Price), format!("+1 POINT ¤{price}"));
        press(&mut app, Item::Take);
        assert!(profile(&app).forge.active().nodes.is_empty(), "no point yet");

        press(&mut app, Item::Point);
        assert_eq!((profile(&app).gold, profile(&app).forge.points), (0, 1));
        assert_eq!(sheet(&mut app, SheetText::Points), "POINTS: 1 OF 1 FREE");
        assert_eq!(sheet(&mut app, SheetText::Take), "TAKE: 1 PT");
        press(&mut app, Item::Take);
        assert!(profile(&app).forge.active().owns(ForgeNode::HearthVigor));
        assert_eq!(sheet(&mut app, SheetText::Points), "POINTS: 0 OF 1 FREE");
        assert_eq!(sheet(&mut app, SheetText::Take), "GIVE BACK: 1 PT");

        press(&mut app, Item::Node(ForgeNode::IronHearth));
        assert_eq!(sheet(&mut app, SheetText::Take), "TAKE A LINKED NODE FIRST");
        let before = profile(&app);
        press(&mut app, Item::Take);
        assert_eq!(profile(&app), before, "not linked: nothing happens");

        press(&mut app, Item::Node(ForgeNode::HearthVigor));
        press(&mut app, Item::Take);
        assert_eq!(profile(&app).forge.free_points(&Tuning::default().forge), 1, "given back");
    }

    #[test]
    fn tabs_switch_builds_with_the_same_points_and_reset_asks_twice() {
        let mut app = app(10_000);
        press(&mut app, Item::Point);
        press(&mut app, Item::Node(ForgeNode::BladeEdge));
        press(&mut app, Item::Take);
        press(&mut app, Item::Tab(2));
        assert_eq!(profile(&app).forge.active_slot(), 2);
        assert!(profile(&app).forge.active().nodes.is_empty(), "a new build starts from zero");
        assert_eq!(sheet(&mut app, SheetText::Points), "POINTS: 1 OF 1 FREE", "with every point");
        press(&mut app, Item::Tab(0));
        let gold = profile(&app).gold;
        press(&mut app, Item::Reset);
        assert!(sheet(&mut app, SheetText::Reset).starts_with("TAP AGAIN"));
        assert!(profile(&app).forge.active().owns(ForgeNode::BladeEdge), "not yet");
        press(&mut app, Item::Reset);
        let after = profile(&app);
        assert!(after.forge.active().nodes.is_empty());
        assert_eq!((after.gold, after.forge.points), (gold, 1), "free, and the point stays");
    }

    #[test]
    fn zoom_stays_in_range_and_back_returns_to_the_main_menu() {
        let mut app = app(0);
        for _ in 0..6 {
            press(&mut app, Item::ZoomIn);
        }
        assert_eq!(app.world().resource::<View>().zoom, ZOOMS.len() - 1);
        press(&mut app, Item::Back);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
    }

    #[test]
    fn a_drag_begun_on_a_node_pans_by_exactly_the_drag() {
        use bevy::camera::NormalizedRenderTarget;
        use bevy::picking::pointer::{Location, PointerButton, PointerId};

        let mut app = app(0);
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let node = items
            .iter(app.world())
            .find(|(_, item)| **item == Item::Node(ForgeNode::Whetstone))
            .map(|(entity, _)| entity)
            .unwrap();
        let location = Location {
            target: NormalizedRenderTarget::None { width: 800, height: 400 },
            position: Vec2::ZERO,
        };
        app.world_mut().trigger(PointerDrag {
            entity: node,
            pointer: Pointer::new(PointerId::Mouse, location),
            button: PointerButton::Primary,
            distance: Vec2::new(12.0, -5.0),
            delta: Vec2::new(12.0, -5.0),
        });
        assert_eq!(app.world().resource::<View>().pan, Vec2::new(12.0, -5.0), "once, at the canvas");
    }

    /// The tabs' strip lies over Back and the tree: a click there must fall
    /// through it, but for the tabs.
    #[test]
    fn the_tabs_strip_lets_clicks_through() {
        let mut app = app(0);
        let mut strips = app.world_mut().query_filtered::<&Pickable, With<TabStrip>>();
        let strips: Vec<Pickable> = strips.iter(app.world()).copied().collect();
        assert_eq!(strips, [Pickable::IGNORE; 2]);
    }

    #[test]
    fn take_is_lit_while_the_node_can_be_had_whatever_has_the_focus() {
        let lit = |app: &mut App| {
            let mut buttons = app.world_mut().query::<(&Item, &BorderColor)>();
            buttons.iter(app.world()).find(|(item, _)| **item == Item::Take).unwrap().1.top == theme::XP
        };
        assert!(!lit(&mut app(0)));
        let mut app = app(1_000);
        press(&mut app, Item::Node(ForgeNode::HearthVigor));
        assert!(!lit(&mut app), "no point yet");
        press(&mut app, Item::Point);
        assert!(lit(&mut app));
        // As the menus do when the focus moves on.
        let mut buttons = app.world_mut().query::<(&Item, &mut BorderColor)>();
        for (_, mut border) in buttons.iter_mut(app.world_mut()) {
            border.set_all(theme::PANEL_BORDER);
        }
        app.update();
        assert!(lit(&mut app), "still");
        press(&mut app, Item::Node(ForgeNode::IronHearth));
        assert!(!lit(&mut app), "not to be had yet");
    }

    #[test]
    fn it_opens_with_the_focus_on_the_node_the_sheet_tells_of() {
        let app = app(0);
        let picked = app.world().resource::<View>().picked;
        assert_ne!(picked, ForgeNode::Start, "the next node to take");
        let focused = app.world().resource::<MenuFocus>().0.expect("a focus");
        assert_eq!(app.world().get::<Item>(focused), Some(&Item::Node(picked)));
    }

    #[test]
    fn a_node_out_of_sight_is_panned_to_and_one_in_sight_is_left_be() {
        // A phone's area over the sheet, at the scale the design has there.
        let (size, scale) = (Vec2::new(844.0, 306.0), 0.54);
        let middle = size * Vec2::new(0.5, ANCHOR_DOWN);
        assert_eq!(pan_into_sight(Vec2::ZERO, Vec2::new(40.0, 20.0), 48.0, size, scale), Vec2::ZERO);
        for spec in &Tuning::default().forge.nodes {
            let offset = Vec2::new(spec.at.0, -spec.at.1) * SPACING;
            let side = node_size(spec.kind, 1.0);
            let at = middle + offset + pan_into_sight(Vec2::ZERO, offset, side, size, scale);
            assert!(at.y - side / 2.0 >= CLEAR_ABOVE * scale - 0.01, "{:?} under the tabs", spec.node);
            assert!(at.y + side / 2.0 <= size.y, "{:?} behind the sheet", spec.node);
            assert!(at.x >= side / 2.0 && at.x <= size.x - side / 2.0, "{:?} off the side", spec.node);
        }
        // A window too small for it all: in the middle, and no panic.
        assert!(pan_into_sight(Vec2::ZERO, Vec2::ZERO, 48.0, Vec2::splat(20.0), 1.0).is_finite());
    }

    #[test]
    fn the_keys_take_the_view_along_but_a_hover_does_not() {
        let mut app = app(0);
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let far = items
            .iter(app.world())
            .find(|(_, item)| **item == Item::Node(ForgeNode::GlassEmber))
            .map(|(entity, _)| entity);
        app.update();
        app.world_mut().resource_mut::<View>().seek = None;
        app.world_mut().resource_mut::<MenuFocus>().0 = far;
        app.update();
        assert_eq!(app.world().resource::<View>().seek, None, "a hover");
        app.world_mut().resource_mut::<MenuInput>().navigate = IVec2::X;
        app.world_mut().resource_mut::<MenuFocus>().0 = far;
        app.update();
        // No layout here, so it waits for one.
        assert_eq!(app.world().resource::<View>().seek, Some(ForgeNode::GlassEmber));
    }

    #[test]
    fn nodes_stay_thumb_sized_at_the_first_zoom() {
        for kind in [NodeKind::Small, NodeKind::Notable, NodeKind::Keystone, NodeKind::Start] {
            assert!(node_size(kind, ZOOMS[FIRST_ZOOM]) >= 44.0);
        }
    }
}
