//! The notices of the open-source software inside the game, opened from the
//! settings: their licences ask that every copy of the game carries them, so
//! they are in it rather than on a web page. `tools/licences.py` writes the
//! text. It is a legal text, the same in every language.

use bevy::prelude::*;
use emberbound_core::{ChangeScreen, GameState, Language, MenuInput, SpriteLibrary};
use emberbound_domain::lexicon::Key;

use crate::menu::{MenuFocus, MenuItem, MenuPressed, back_button};
use crate::theme::{self, font};
use crate::widgets::{FixedSize, TITLE_ROOM, label, say, set_text, text_shadow, title_beside_back};

const NOTICES: &str = include_str!("../../../docs/licences/third-party.txt");

/// A page of [`font::SMALL`]: no character of it is wider than 12 design
/// pixels, and a line is under 20 tall.
const COLUMNS: usize = 96;
const LINES: usize = 28;
const PAGE_WIDTH: f32 = 1160.0;
const PAGE_HEIGHT: f32 = 560.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Licences), spawn_screen)
        .add_systems(OnExit(GameState::Licences), |mut commands: Commands| {
            commands.remove_resource::<Pages>();
        })
        .add_systems(Update, (turn, show, go_back).chain().run_if(in_state(GameState::Licences)));
}

/// The notices laid out, and the page open.
#[derive(Resource)]
struct Pages {
    pages: Vec<String>,
    open: usize,
}

impl Pages {
    fn number(&self) -> String {
        format!("{} / {}", self.open + 1, self.pages.len())
    }
}

/// A button of the screen: Back, or one that turns this many pages.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Back,
    Turn(i32),
}

#[derive(Component)]
struct PageText;

#[derive(Component)]
struct PageNumber;

/// `text` in lines of at most [`COLUMNS`] characters, broken between words
/// where there are any.
fn wrapped(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        let mut room = COLUMNS;
        for word in paragraph.split(' ') {
            let mut word: Vec<char> = word.chars().collect();
            if !line.is_empty() && word.len() + 1 > room {
                lines.push(std::mem::take(&mut line));
                room = COLUMNS;
            }
            while word.len() > COLUMNS {
                let rest = word.split_off(COLUMNS);
                lines.push(word.into_iter().collect());
                word = rest;
            }
            if !line.is_empty() {
                line.push(' ');
                room -= 1;
            }
            room -= word.len();
            line.extend(word);
        }
        lines.push(line);
    }
    lines
}

fn paged(text: &str) -> Vec<String> {
    wrapped(text).chunks(LINES).map(|lines| lines.join("\n")).collect()
}

fn spawn_screen(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    mut focus: ResMut<MenuFocus>,
) {
    let lang = language.0;
    let pages = Pages { pages: paged(NOTICES), open: 0 };
    commands
        .spawn((
            DespawnOnExit(GameState::Licences),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(10),
                padding: UiRect::top(px(TITLE_ROOM)),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn((
                label(say(lang, Key::Licences), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn((Button::Back, back_button(1000, say(lang, Key::Back), &library)));
            root.spawn((
                PageText,
                FixedSize,
                label(pages.pages[0].clone(), font::SMALL, theme::PARCHMENT),
                Node { width: px(PAGE_WIDTH), height: px(PAGE_HEIGHT), ..default() },
            ));
            root.spawn(Node { column_gap: px(16), align_items: AlignItems::Center, ..default() })
                .with_children(|row| {
                    row.spawn(turn_button(1, -1, "<"));
                    row.spawn((
                        Node { width: px(140), justify_content: JustifyContent::Center, ..default() },
                        children![(PageNumber, label(pages.number(), font::BODY, theme::XP))],
                    ));
                    focus.0 = Some(row.spawn(turn_button(0, 1, ">")).id());
                });
        });
    commands.insert_resource(pages);
}

fn turn_button(order: u32, by: i32, sign: &str) -> impl Bundle {
    (
        Button::Turn(by),
        MenuItem { order, adjustable: false },
        Node {
            width: px(120),
            padding: UiRect::axes(px(16), px(8)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(sign, font::BODY, theme::PARCHMENT)],
    )
}

/// The buttons, left/right and a flick all turn the pages, round from the
/// last to the first.
fn turn(
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<&Button>,
    input: Res<MenuInput>,
    mut pages: ResMut<Pages>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let mut by = input.navigate.x.signum() + input.swipe;
    for press in pressed.read() {
        match buttons.get(press.item) {
            Ok(Button::Back) => {
                screens.write(ChangeScreen(GameState::Settings));
            }
            Ok(Button::Turn(pages)) => by += pages,
            Err(_) => {}
        }
    }
    if by != 0 {
        pages.open = (pages.open as i32 + by).rem_euclid(pages.pages.len() as i32) as usize;
    }
}

fn show(
    pages: Res<Pages>,
    mut page: Query<&mut Text, (With<PageText>, Without<PageNumber>)>,
    mut number: Query<&mut Text, With<PageNumber>>,
) {
    if !pages.is_changed() {
        return;
    }
    if let (Ok(mut page), Ok(mut number)) = (page.single_mut(), number.single_mut()) {
        set_text(&mut page, pages.pages[pages.open].clone());
        set_text(&mut number, pages.number());
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::Settings));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;

    use super::*;

    #[test]
    fn the_pages_hold_every_word_within_their_lines() {
        let pages = paged(NOTICES);
        for page in &pages {
            assert!(page.lines().count() <= LINES);
            assert!(page.lines().all(|line| line.chars().count() <= COLUMNS), "{page}");
        }
        let words = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(words(&pages.join("\n")), words(NOTICES));
        let long = "x".repeat(COLUMNS * 2 + 5);
        assert_eq!(wrapped(&format!("a {long} b")).concat().replace(' ', ""), format!("a{long}b"));
    }

    /// The pixel font has no other characters: `tools/licences.py` spells
    /// names without them.
    #[test]
    fn the_notices_are_in_plain_characters_and_name_what_the_game_is_made_with() {
        assert!(NOTICES.chars().all(|char| char == '\n' || (' '..='~').contains(&char)));
        for part in ["bevy (MIT)", "wgpu (MIT)", "AndroidX", "THE MIT LICENCE", "THE APACHE LICENSE 2.0"] {
            assert!(NOTICES.contains(part), "{part}");
        }
    }

    #[test]
    fn the_pages_turn_both_ways_and_back_leads_to_the_settings() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_plugins(plugin);
        app.insert_state(GameState::Licences);
        app.update();
        let shown = |app: &mut App| {
            app.world_mut().query_filtered::<&Text, With<PageText>>().single(app.world()).unwrap().0.clone()
        };
        let pages = paged(NOTICES);
        assert_eq!(shown(&mut app), pages[0]);
        let next = app.world().resource::<MenuFocus>().0.unwrap();
        app.world_mut().write_message(MenuPressed { item: next, step: 1 });
        app.update();
        assert_eq!(shown(&mut app), pages[1]);
        for _ in 0..2 {
            app.world_mut().resource_mut::<MenuInput>().swipe = -1;
            app.update();
        }
        assert_eq!(shown(&mut app), pages[pages.len() - 1], "round to the last");
        app.world_mut().resource_mut::<MenuInput>().swipe = 0;
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        let mut asked = app.world_mut().resource_mut::<Messages<ChangeScreen>>();
        assert!(asked.drain().any(|asked| asked == ChangeScreen(GameState::Settings)));
    }
}
