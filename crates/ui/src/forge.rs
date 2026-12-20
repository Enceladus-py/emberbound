//! The Forge, reached from the main menu: lasting upgrades bought with gold
//! between runs (#64; `emberbound_domain::forge`). The wallet sits top
//! right; under the title, one row per upgrade with its name, what each rank
//! gives, the ranks bought so far and a Buy button priced for the next rank,
//! which reads Maxed once every rank is bought. Buying spends gold from the
//! profile, which is saved like any other change to it. A press while short
//! of gold, or once maxed, does nothing. Back, or the back input, returns to
//! the main menu.

use bevy::prelude::*;
use emberbound_core::{ChangeScreen, GameState, Language, MenuInput, PlayerProfile};
use emberbound_domain::forge::{ForgeUpgrade, GREED_PERCENT, MAX_RANK, MIGHT_PERCENT, VITALITY_HEALTH};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::Profile;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, button};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, corner_title, label, panel, say, say_with, set_text, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Forge), spawn_forge)
        .add_systems(Update, (choose, go_back, refresh).chain().run_if(in_state(GameState::Forge)));
}

/// An upgrade's row; it fits the 960 design pixel minimum width.
const ROW_WIDTH: f32 = 900.0;
/// Room for the ranks ("Kademe 5/5") and the Buy button (at most "Buy for
/// 2250 gold"), so the columns line up from row to row.
const RANK_WIDTH: f32 = 180.0;
const BUY_WIDTH: f32 = 340.0;
const BACK_WIDTH: f32 = 220.0;

/// What a button on the screen does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Buy(ForgeUpgrade),
    Back,
}

/// The gold in the wallet.
#[derive(Component)]
struct Wallet;

/// The ranks bought of an upgrade.
#[derive(Component)]
struct RankText(ForgeUpgrade);

/// An upgrade's Buy caption: its next price, or Maxed.
#[derive(Component)]
struct BuyCaption(ForgeUpgrade);

/// What each rank of `upgrade` gives.
fn effect(upgrade: ForgeUpgrade, lang: Lang) -> String {
    let key = Key::ForgeEffect(upgrade);
    match upgrade {
        ForgeUpgrade::Vitality => say_with(lang, key, &[&VITALITY_HEALTH]),
        ForgeUpgrade::Might => say_with(lang, key, &[&MIGHT_PERCENT]),
        ForgeUpgrade::Greed => say_with(lang, key, &[&GREED_PERCENT]),
    }
}

fn rank_text(profile: &Profile, upgrade: ForgeUpgrade, lang: Lang) -> String {
    say_with(lang, Key::ForgeRank, &[&profile.forge.rank(upgrade), &MAX_RANK])
}

/// The Buy button's caption and its colour: muted while the wallet is short.
fn buy_caption(profile: &Profile, upgrade: ForgeUpgrade, lang: Lang) -> (String, Color) {
    match profile.forge.next_cost(upgrade) {
        Some(cost) => {
            let color = if profile.gold >= cost { theme::XP } else { theme::MUTED };
            (say_with(lang, Key::ForgeBuyFor, &[&cost]), color)
        }
        None => (say(lang, Key::ForgeMaxed), theme::MOSS),
    }
}

/// Whether the next rank of `upgrade` can be bought now.
fn affordable(profile: &Profile, upgrade: ForgeUpgrade) -> bool {
    profile.forge.next_cost(upgrade).is_some_and(|cost| profile.gold >= cost)
}

fn spawn_forge(
    mut commands: Commands,
    fire: Res<HearthFire>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands
        .spawn((
            DespawnOnExit(GameState::Forge),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(18),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(&fire, MENU_DIM));
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    Wallet,
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                )],
            ));
            root.spawn((
                label(say(lang, Key::MenuForge), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                corner_title(),
            ));
            root.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), ..default() })
                .with_children(|list| {
                    for (order, upgrade) in ForgeUpgrade::ALL.into_iter().enumerate() {
                        list.spawn(upgrade_row(order as u32, upgrade, &profile, lang));
                    }
                });
            let back = ForgeUpgrade::ALL.len() as u32;
            root.spawn((Item::Back, button(back, say(lang, Key::Back), font::BODY, BACK_WIDTH)));
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
}

/// One upgrade: its name and effect, its ranks, and its Buy button.
fn upgrade_row(order: u32, upgrade: ForgeUpgrade, profile: &Profile, lang: Lang) -> impl Bundle + use<> {
    let (caption, color) = buy_caption(profile, upgrade, lang);
    (
        panel(Node {
            width: px(ROW_WIDTH),
            padding: UiRect::axes(px(16), px(8)),
            column_gap: px(14),
            align_items: AlignItems::Center,
            ..default()
        }),
        children![
            (
                Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, row_gap: px(2), ..default() },
                children![
                    label(say(lang, Key::ForgeUpgrade(upgrade)), font::BODY, theme::PARCHMENT),
                    label(effect(upgrade, lang), font::SMALL, theme::MUTED),
                ],
            ),
            (
                RankText(upgrade),
                label(rank_text(profile, upgrade, lang), font::BODY, theme::XP),
                Node { width: px(RANK_WIDTH), ..default() },
            ),
            (
                Item::Buy(upgrade),
                MenuItem { order, adjustable: false },
                Node {
                    width: px(BUY_WIDTH),
                    padding: UiRect::axes(px(16), px(8)),
                    border: px(3).all(),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::PANEL_BORDER),
                children![(BuyCaption(upgrade), label(caption, font::BODY, color))],
            ),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    mut profile: ResMut<PlayerProfile>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        match items.get(press.item) {
            // Short of gold or maxed: nothing happens, and the profile is
            // not even touched, so nothing is saved.
            Ok(&Item::Buy(upgrade)) if affordable(&profile, upgrade) => {
                _ = profile.upgrade_forge(upgrade);
            }
            Ok(&Item::Back) => {
                screens.write(ChangeScreen(GameState::MainMenu));
            }
            _ => {}
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

type ForgeTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        Option<&'static RankText>,
        Option<&'static BuyCaption>,
        Has<Wallet>,
    ),
    Or<(With<RankText>, With<BuyCaption>, With<Wallet>)>,
>;

/// The wallet, the ranks and the prices follow the profile.
fn refresh(profile: Res<PlayerProfile>, language: Res<Language>, mut texts: ForgeTexts) {
    if !profile.is_changed() {
        return;
    }
    let lang = language.0;
    for (mut text, mut color, rank, buy, wallet) in &mut texts {
        let (shown, tint) = if let Some(RankText(upgrade)) = rank {
            (rank_text(&profile, *upgrade, lang), theme::XP)
        } else if let Some(BuyCaption(upgrade)) = buy {
            buy_caption(&profile, *upgrade, lang)
        } else if wallet {
            (say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP)
        } else {
            continue;
        };
        set_text(&mut text, shown);
        color.set_if_neq(TextColor(tint));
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

    fn caption(app: &mut App, upgrade: ForgeUpgrade) -> String {
        let mut captions = app.world_mut().query::<(&BuyCaption, &Text)>();
        captions.iter(app.world()).find(|(caption, _)| caption.0 == upgrade).unwrap().1.0.clone()
    }

    fn ranks(app: &mut App, upgrade: ForgeUpgrade) -> String {
        let mut ranks = app.world_mut().query::<(&RankText, &Text)>();
        ranks.iter(app.world()).find(|(rank, _)| rank.0 == upgrade).unwrap().1.0.clone()
    }

    fn wallet(app: &mut App) -> String {
        let mut wallet = app.world_mut().query_filtered::<&Text, With<Wallet>>();
        wallet.single(app.world()).unwrap().0.clone()
    }

    fn profile(app: &App) -> Profile {
        app.world().resource::<PlayerProfile>().0.clone()
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn each_upgrade_says_what_a_rank_gives() {
        assert_eq!(effect(ForgeUpgrade::Vitality, Lang::En), "+5 MAX HEALTH A RANK");
        assert_eq!(effect(ForgeUpgrade::Might, Lang::En), "+3% ATTACK DAMAGE A RANK");
        assert_eq!(effect(ForgeUpgrade::Greed, Lang::Tr), "KADEME BAŞINA +%5 TUR ALTINI");
    }

    #[test]
    fn buying_a_rank_spends_gold_and_raises_the_rank() {
        let mut app = app(250);
        assert_eq!(caption(&mut app, ForgeUpgrade::Vitality), "BUY FOR 100 GOLD");
        assert_eq!(ranks(&mut app, ForgeUpgrade::Vitality), "RANK 0/5");
        assert_eq!(wallet(&mut app), "250 GOLD");

        press(&mut app, Item::Buy(ForgeUpgrade::Vitality));
        let bought = profile(&app);
        assert_eq!((bought.gold, bought.forge.rank(ForgeUpgrade::Vitality)), (150, 1));
        assert_eq!(bought.forge.rank(ForgeUpgrade::Might), 0, "the other upgrades are untouched");
        assert_eq!(caption(&mut app, ForgeUpgrade::Vitality), "BUY FOR 300 GOLD");
        assert_eq!(ranks(&mut app, ForgeUpgrade::Vitality), "RANK 1/5");
        assert_eq!(wallet(&mut app), "150 GOLD");
    }

    #[test]
    fn buying_while_short_or_maxed_changes_nothing() {
        let mut app = app(149);
        let before = profile(&app);
        press(&mut app, Item::Buy(ForgeUpgrade::Might));
        assert_eq!(profile(&app), before, "the Might rank costs 150");
        assert_eq!(caption(&mut app, ForgeUpgrade::Might), "BUY FOR 150 GOLD");

        app.world_mut().resource_mut::<PlayerProfile>().forge.set(ForgeUpgrade::Greed, MAX_RANK);
        app.world_mut().resource_mut::<PlayerProfile>().gold = 10_000;
        app.update();
        assert_eq!(caption(&mut app, ForgeUpgrade::Greed), "MAXED");
        assert_eq!(ranks(&mut app, ForgeUpgrade::Greed), "RANK 5/5");
        let before = profile(&app);
        press(&mut app, Item::Buy(ForgeUpgrade::Greed));
        assert_eq!(profile(&app), before);
    }

    #[test]
    fn back_and_the_back_input_return_to_the_main_menu() {
        let mut app = app(0);
        press(&mut app, Item::Back);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
    }
}
