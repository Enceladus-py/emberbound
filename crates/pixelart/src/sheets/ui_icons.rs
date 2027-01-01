//! The 16x16 interface icons: one per [`UiIcon`], for menu buttons, tabs and
//! the HUD. Each is a bold silhouette drawn in white, shaded a step darker
//! along its lower and right edges, inside the plum outline, so the UI can
//! tint it with any colour and it still reads at twice its size on a phone.

use crate::UiIcon;
use crate::canvas::{CLEAR, Canvas};
use crate::palette::*;

/// One icon per [`UiIcon`], in its order.
pub fn icons() -> Vec<Canvas> {
    UiIcon::ALL.iter().map(|icon| finish(&draw(*icon))).collect()
}

/// Shades the white of a silhouette along its lower and right edges, then
/// rings it with the plum outline.
fn finish(c: &Canvas) -> Canvas {
    c.bevel(WHITE, WHITE, STEEL, 0, 1).outlined(OUTLINE)
}

/// Every pixel `(x, y)` for which `inside` holds, in white.
fn shape(inside: impl Fn(i32, i32) -> bool) -> Canvas {
    let mut c = Canvas::new(16, 16);
    for y in 0..16 {
        for x in 0..16 {
            if inside(x, y) {
                c.set(x, y, WHITE);
            }
        }
    }
    c
}

/// `half` drawn again turned half a turn about the frame's centre.
fn twice_round(half: Canvas) -> Canvas {
    let mut c = half.clone();
    c.blit(&half.turned_left().turned_left(), 0, 0);
    c
}

fn draw(icon: UiIcon) -> Canvas {
    match icon {
        UiIcon::Back => art(&[
            "................",
            "................",
            ".........wwww...",
            "........wwww....",
            ".......wwww.....",
            "......wwww......",
            ".....wwww.......",
            "....wwww........",
            "....wwww........",
            ".....wwww.......",
            "......wwww......",
            ".......wwww.....",
            "........wwww....",
            ".........wwww...",
            "................",
            "................",
        ]),
        UiIcon::Settings => art(&[
            "................",
            "......wwww......",
            "..ww..wwww..ww..",
            "..wwwwwwwwwwww..",
            "...wwwwwwwwww...",
            "...wwwwwwwwww...",
            ".wwwwww..wwwwww.",
            ".wwwww....wwwww.",
            ".wwwww....wwwww.",
            ".wwwwww..wwwwww.",
            "...wwwwwwwwww...",
            "...wwwwwwwwww...",
            "..wwwwwwwwwwww..",
            "..ww..wwww..ww..",
            "......wwww......",
            "................",
        ]),
        UiIcon::Records => art(&[
            "................",
            "................",
            "...wwwwwwwwww...",
            ".wwwwwwwwwwwwww.",
            ".w..ww4wwwww..w.",
            ".w..ww4wwwww..w.",
            "..w.wwwwwwww.w..",
            "...wwwwwwwwww...",
            ".....wwwwww.....",
            "......wwww......",
            ".......ww.......",
            ".......ww.......",
            "......wwww......",
            "....wwwwwwww....",
            "....wwwwwwww....",
            "................",
        ]),
        UiIcon::Forge => art(&[
            "................",
            "................",
            ".............ww.",
            "............ww..",
            "...........ww...",
            "......wwwwww....",
            "......wwwwww....",
            "......wwwwww....",
            "................",
            ".wwwwwwwwwwwww..",
            "...wwwwwwwwwww..",
            ".....wwwwwww....",
            "......wwwww.....",
            ".....wwwwwww....",
            "....wwwwwwwww...",
            "................",
        ]),
        UiIcon::Equipment => art(&[
            "................",
            "......w44w......",
            ".....ww44ww.....",
            "....www44www....",
            "...wwwwwwwwww...",
            "...wwwwwwwwww...",
            "..wwwwwwwwwwww..",
            "..wwooooooooww..",
            "..wwooooooooww..",
            "..wwwwwoowwwww..",
            "..wwwwwoowwwww..",
            "..wwwwwoowwwww..",
            ".wwwwwwoowwwwww.",
            ".wwwwww..wwwwww.",
            "................",
            "................",
        ]),
        UiIcon::Shop => art(&[
            "................",
            "................",
            "....www..www....",
            ".....wwwwww.....",
            "......wwww......",
            ".....222222.....",
            ".....wwwwww.....",
            "....wwwwwwww....",
            "...wwwwwwwwww...",
            "..wwwwwww33www..",
            "..wwwwww3ww3ww..",
            "..wwwwww3ww3ww..",
            "..wwwwwww33www..",
            "...wwwwwwwwww...",
            "....wwwwwwww....",
            "................",
        ]),
        UiIcon::Daily => art(&[
            "................",
            ".......ww.......",
            "..ww...ww...ww..",
            "..ww........ww..",
            "......wwww......",
            ".....wwwwww.....",
            "....wwwwwwww....",
            ".ww.wwwwwwww.ww.",
            ".ww.wwwwwwww.ww.",
            "....wwwwwwww....",
            ".....wwwwww.....",
            "......wwww......",
            "..ww........ww..",
            "..ww...ww...ww..",
            ".......ww.......",
            "................",
        ]),
        UiIcon::Play => {
            let widths = [2, 3, 5, 6, 8, 9, 9, 8, 6, 5, 3, 2];
            shape(|x, y| (2..14).contains(&y) && x >= 4 && x < 4 + widths[(y - 2) as usize])
        }
        UiIcon::Pause => shape(|x, y| (2..14).contains(&y) && ((4..7).contains(&x) || (9..12).contains(&x))),
        UiIcon::Kills => art(&[
            "................",
            "................",
            "................",
            ".....wwwwww.....",
            "....wwwwwwww....",
            "...wwwwwwwwww...",
            "...wwwwwwwwww...",
            "...wooowwooow...",
            "...wooowwooow...",
            "...wwwwoowwww...",
            "....wwwwwwww....",
            ".....wowwow.....",
            ".....wwwwww.....",
            "................",
            "................",
            "................",
        ]),
        UiIcon::Clock => {
            let mut c = Canvas::new(16, 16);
            c.disc(8.0, 8.0, 6.6, WHITE);
            c.disc(8.0, 8.0, 5.1, STEEL);
            c.disc(8.0, 8.0, 4.4, WHITE);
            // The hands: one up to twelve, one out to three.
            c.fill_rect(7, 3, 2, 6, OUTLINE);
            c.fill_rect(7, 7, 4, 2, OUTLINE);
            c
        }
        UiIcon::Dragon => art(&[
            "................",
            ".w..............",
            ".ww.............",
            "..www...........",
            "..wwwwww........",
            "..wwwwwwwwww.w..",
            "..wwwowwwwwwwww.",
            "..wwwwwwwwwwwww.",
            ".wwwwwwww...w...",
            "..wwwwwww.......",
            ".wwwwwwwwwwwww..",
            "..wwwwwwww......",
            ".wwwwwww........",
            "...wwwww........",
            "................",
            "................",
        ]),
        UiIcon::Scales => art(&[
            "................",
            "................",
            "......wwww......",
            "....wwwwwwww....",
            "...wwwwwwwwww...",
            "..wwwwwww3wwww..",
            "..wwwwwww3wwww..",
            "..wwwwwww3wwww..",
            "..wwwwwww3wwww..",
            "...wwwwww3www...",
            "...wwwwww3www...",
            "....wwwww3ww....",
            ".....wwww3w.....",
            "......wwww......",
            ".......ww.......",
            "................",
        ]),
        UiIcon::Lock => art(&[
            "................",
            "................",
            "......wwww......",
            ".....wwwwww.....",
            "....www..www....",
            "....ww....ww....",
            "....ww....ww....",
            "....ww....ww....",
            "..wwwwwwwwwwww..",
            "..wwwwwwwwwwww..",
            "..wwwwwoowwwww..",
            "..wwwwwoowwwww..",
            "..wwwwwoowwwww..",
            "..wwwwwwwwwwww..",
            "..wwwwwwwwwwww..",
            "................",
        ]),
        UiIcon::Check => art(&[
            "................",
            "................",
            "................",
            "............www.",
            "...........www..",
            "..........www...",
            ".........www....",
            ".ww.....www.....",
            ".www...www......",
            "..www.www.......",
            "...wwwww........",
            "....www.........",
            ".....w..........",
            "................",
            "................",
            "................",
        ]),
        UiIcon::Reroll => twice_round(art(&[
            "................",
            ".....wwwww......",
            "...wwwwwwwww....",
            "..www.....www...",
            ".www.......ww...",
            ".ww.......wwwww.",
            "...........www..",
            "............w...",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
        ])),
        UiIcon::Banish => shape(|x, y| {
            (2..14).contains(&x) && (2..14).contains(&y) && ((x - y).abs() <= 1 || (x + y - 15).abs() <= 1)
        }),
        UiIcon::Heroes => art(&[
            "................",
            ".......ww.......",
            "......wwww......",
            "......w33w......",
            "......w33w......",
            "......w33w......",
            "......w33w......",
            "......w33w......",
            "......wwww......",
            "...wwwwwwwwww...",
            "...wwwwwwwwww...",
            ".......ww.......",
            ".......ww.......",
            "......wwww......",
            "......wwww......",
            "................",
        ]),
        UiIcon::Realms => {
            let mut c = Canvas::new(16, 16);
            // A small peak behind, then a tall one, each under a snow cap.
            c.polygon(&[(4.5, 6.0), (9.0, 14.0), (1.0, 14.0)], STONE_LIGHT);
            c.polygon(&[(4.5, 6.0), (6.2, 9.0), (5.0, 8.5), (4.0, 9.2), (2.8, 9.0)], WHITE);
            c.polygon(&[(9.5, 2.0), (15.0, 14.0), (4.0, 14.0)], STEEL);
            c.polygon(&[(9.5, 2.0), (12.2, 7.8), (11.0, 7.0), (9.6, 8.4), (8.2, 7.0), (6.8, 7.8)], WHITE);
            c.fill_rect(0, 14, 16, 2, CLEAR);
            c
        }
        UiIcon::Close => shape(|x, y| {
            (4..12).contains(&x)
                && (4..12).contains(&y)
                && (x == y || x == y + 1 || x + y == 14 || x + y == 15)
        }),
        UiIcon::Star => {
            let mut c = Canvas::new(16, 16);
            let points: Vec<(f32, f32)> = (0..10)
                .map(|i| {
                    let r = if i % 2 == 0 { 7.4 } else { 3.0 };
                    let a = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
                    (8.0 + r * a.cos(), 8.6 + r * a.sin())
                })
                .collect();
            c.polygon(&points, WHITE);
            c
        }
        UiIcon::Heart => art(&[
            "................",
            "................",
            "...wwww..wwww...",
            "..wwwwwwwwwwww..",
            ".wwwwwwwwwwwwww.",
            ".wwwwwwwwwwwwww.",
            ".wwwwwwwwwwwwww.",
            ".wwwwwwwwwwwwww.",
            "..wwwwwwwwwwww..",
            "...wwwwwwwwww...",
            "....wwwwwwww....",
            ".....wwwwww.....",
            "......wwww......",
            ".......ww.......",
            "................",
            "................",
        ]),
        UiIcon::PotionHeal => art(&[
            "................",
            "......wwww......",
            "......wwww......",
            ".......ww.......",
            ".......ww.......",
            "......wwww......",
            "....wwwwwwww....",
            "...wwwww.wwww...",
            "..wwwww...wwww..",
            "..wwww.....www..",
            "..wwwww...wwww..",
            "..wwwwww.wwwww..",
            "...wwwwwwwwww...",
            "....wwwwwwww....",
            "................",
            "................",
        ]),
        UiIcon::PotionShield => art(&[
            "................",
            ".....wwwwww.....",
            ".....wwwwww.....",
            "......wwww......",
            "...wwwwwwwwww...",
            "..wwwwwwwwwwww..",
            "..www......www..",
            "..www......www..",
            "..wwww....wwww..",
            "..wwww....wwww..",
            "..wwwww..wwwww..",
            "..wwwwwwwwwwww..",
            "..wwwwwwwwwwww..",
            "...wwwwwwwwww...",
            "................",
            "................",
        ]),
        UiIcon::PotionSwift => art(&[
            "................",
            "........www.....",
            "........www.....",
            "........w.w.....",
            ".www....w.w.....",
            "..wwww..w.w.....",
            "...wwwwww.w.....",
            "....wwwww.w.....",
            ".......ww.w.....",
            "......wwwwww....",
            "......wwwwww....",
            "......wwwwww....",
            "......wwwwww....",
            ".......wwww.....",
            "................",
            "................",
        ]),
        UiIcon::PotionFury => art(&[
            "................",
            "......wwww......",
            "......wwww......",
            ".......ww.......",
            "......wwww......",
            ".....wwwwww.....",
            "....wwww.www....",
            "...wwww..wwww...",
            "...www....www...",
            "..wwww.....www..",
            "..www.......ww..",
            "..www.......ww..",
            "..wwww.....www..",
            "...wwwwwwwwww...",
            "................",
            "................",
        ]),
        UiIcon::PotionMagnet => art(&[
            "................",
            "................",
            "....wwwwwwww....",
            "...wwwwwwwwww...",
            "..wwww....wwww..",
            "..www......www..",
            "..www......www..",
            "..www......www..",
            "..www......www..",
            "..www......www..",
            "..www......www..",
            "..www......www..",
            "................",
            "..www......www..",
            "..www......www..",
            "................",
        ]),
        UiIcon::Crown => art(&[
            "................",
            "................",
            ".......ww.......",
            ".ww....ww....ww.",
            ".ww...wwww...ww.",
            ".www..wwww..www.",
            ".wwwwwwwwwwwwww.",
            ".wwwwwwwwwwwwww.",
            "..wwwwwwwwwwww..",
            "..wwwwwwwwwwww..",
            "..wwwwwwwwwwww..",
            "................",
            "..wwwwwwwwwwww..",
            "..wwwwwwwwwwww..",
            "................",
            "................",
        ]),
    }
}
