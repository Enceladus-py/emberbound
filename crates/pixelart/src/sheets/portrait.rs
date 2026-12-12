//! The 32x32 hero portraits of the HUD: each hero's bust in a carved brass
//! frame, one frame per [`PortraitBust`], [`PortraitFace`] and blink (see
//! [`crate::portrait_frame`]). The busts share one head, so the faces line
//! up: only the headwear and the shoulders tell the heroes apart, and the
//! face layer goes on top of both.

use crate::canvas::{Canvas, Rgba};
use crate::palette::*;
use crate::{PortraitBust, PortraitFace};

const SIZE: i32 = 32;
/// The first and last pixel inside the frame.
const INNER: (i32, i32) = (3, 28);
/// The head's centre: the eyes sit either side of it, the mouth below.
const CX: f32 = 15.5;

/// Every portrait, in [`crate::portrait_frame`] order.
pub fn portraits() -> Vec<Canvas> {
    let mut frames = Vec::new();
    for bust in PortraitBust::ALL {
        let body = bust_canvas(bust);
        for face in PortraitFace::ALL {
            for blink in [false, true] {
                frames.push(portrait(&body, face, blink));
            }
        }
    }
    frames
}

fn portrait(body: &Canvas, face: PortraitFace, blink: bool) -> Canvas {
    let mut c = frame(face == PortraitFace::Bloodied);
    let mut bust = body.clone();
    draw_face(&mut bust, face, blink && face != PortraitFace::Ouch);
    for y in INNER.0..=INNER.1 {
        for x in INNER.0..=INNER.1 {
            let color = bust.get(x, y);
            if color[3] > 0 {
                c.set(x, y, color);
            }
        }
    }
    c
}

/// The brass frame around a dark backdrop with a dim halo behind the head.
/// A bloodied hero's frame is cracked.
fn frame(cracked: bool) -> Canvas {
    let mut c = Canvas::filled(SIZE as u32, SIZE as u32, OUTLINE);
    c.fill_rect(1, 1, SIZE - 2, SIZE - 2, TAN);
    // Lit from the top-left.
    c.fill_rect(1, 1, SIZE - 2, 1, GOLD);
    c.fill_rect(1, 1, 1, SIZE - 2, GOLD);
    c.fill_rect(1, SIZE - 2, SIZE - 2, 1, BARK);
    c.fill_rect(SIZE - 2, 1, 1, SIZE - 2, BARK);
    for (x, y) in [(1, 1), (SIZE - 2, 1), (1, SIZE - 2), (SIZE - 2, SIZE - 2)] {
        c.set(x, y, STEEL);
    }
    c.fill_rect(2, 2, SIZE - 4, SIZE - 4, BARK_DARK);
    c.fill_rect(INNER.0, INNER.0, INNER.1 - INNER.0 + 1, INNER.1 - INNER.0 + 1, COAL);
    c.disc(CX, 14.0, 10.0, NAVY);
    if cracked {
        for (x, y) in [(23, 0), (23, 1), (24, 1), (24, 2), (25, 2), (2, 22), (1, 23), (2, 24), (1, 25)] {
            c.set(x, y, COAL);
        }
        c.set(25, 3, STONE_DARK);
    }
    c
}

/// The hero's head, neck, headwear and shoulders, outlined, with no face yet.
fn bust_canvas(bust: PortraitBust) -> Canvas {
    let mut c = Canvas::new(SIZE as u32, SIZE as u32);
    let neck = |c: &mut Canvas| c.fill_rect(13, 21, 6, 4, TAN);
    let face = |c: &mut Canvas| c.ellipse(CX, 16.5, 6.0, 6.5, SKIN);
    match bust {
        PortraitBust::Warrior => {
            // Red cloak over a blue tunic with a gold buckle, a steel helm
            // with cheek guards and a red plume.
            c.ellipse(CX, 31.0, 12.5, 7.0, RED);
            c.ellipse(CX, 32.0, 6.0, 7.0, BLUE);
            c.fill_rect(15, 27, 2, 2, GOLD);
            neck(&mut c);
            c.ellipse(CX, 12.5, 7.5, 6.5, STEEL);
            c.ellipse(CX - 2.0, 10.5, 3.5, 3.0, WHITE);
            c.ellipse(CX, 17.0, 5.5, 5.5, SKIN);
            c.fill_rect(8, 12, 2, 8, STONE_LIGHT);
            c.fill_rect(22, 12, 2, 8, STONE_LIGHT);
            c.fill_rect(9, 11, 14, 1, STONE);
            c.fill_rect(14, 3, 4, 3, RED);
            c.fill_rect(15, 3, 2, 1, CORAL);
        }
        PortraitBust::Ranger => {
            // A green hood with a point, a tan jerkin and a quiver strap.
            c.ellipse(CX, 31.0, 12.5, 7.0, GREEN);
            c.ellipse(CX, 32.0, 5.5, 7.0, TAN);
            c.line((9.0, 25.0), (20.0, 30.0), 1.0, BARK);
            neck(&mut c);
            c.polygon(&[(9.0, 12.0), (19.0, 3.0), (22.5, 12.0)], GREEN_DEEP);
            c.ellipse(CX, 15.0, 8.5, 8.5, GREEN_DEEP);
            c.ellipse(CX - 1.0, 13.5, 7.0, 7.0, GREEN);
            face(&mut c);
            c.fill_rect(10, 10, 12, 2, GREEN_DEEP);
        }
        PortraitBust::Emberseer => {
            // A violet hood and robe, gold trim round the face and down the front.
            c.ellipse(CX, 31.0, 12.5, 7.0, VIOLET);
            c.fill_rect(15, 25, 2, 4, GOLD);
            neck(&mut c);
            c.ellipse(CX, 14.5, 8.5, 9.0, PLUM);
            c.ellipse(CX - 1.0, 13.0, 6.5, 6.5, VIOLET);
            c.ellipse(CX, 16.5, 7.0, 7.5, GOLD);
            face(&mut c);
            c.fill_rect(10, 10, 12, 1, PLUM);
        }
        PortraitBust::Duelist => {
            // A charcoal hood, and a sky-blue scarf wound up to the chin.
            c.ellipse(CX, 31.0, 12.5, 7.0, STONE_DARK);
            c.ellipse(CX, 14.5, 8.5, 9.0, COAL);
            c.ellipse(CX - 1.0, 12.5, 6.5, 6.0, STONE_DARK);
            face(&mut c);
            c.fill_rect(10, 10, 12, 2, COAL);
            c.fill_rect(10, 21, 12, 4, SKY);
            c.fill_rect(10, 24, 12, 1, BLUE);
            c.fill_rect(19, 24, 3, 4, SKY);
        }
        PortraitBust::Bastion => {
            // A gold tabard between stone pauldrons, and a great helm with
            // its visor open.
            c.ellipse(CX, 31.0, 12.5, 7.0, STONE);
            c.ellipse(CX, 32.0, 7.0, 8.0, GOLD);
            c.fill_rect(15, 26, 2, 3, ORANGE);
            c.fill_rect(9, 7, 14, 16, STONE);
            c.fill_rect(10, 5, 12, 2, STONE);
            c.fill_rect(9, 7, 3, 15, STONE_LIGHT);
            c.fill_rect(10, 5, 5, 2, STONE_LIGHT);
            c.fill_rect(10, 11, 12, 10, STONE_DARK);
            c.fill_rect(11, 12, 10, 9, SKIN);
            c.fill_rect(15, 7, 2, 4, STONE_DARK);
        }
        PortraitBust::Wyrmcaller => {
            // A sand robe with a bone clasp, a green hood and two horns.
            c.ellipse(CX, 31.0, 12.5, 7.0, SAND);
            c.ellipse(CX + 3.0, 32.0, 5.0, 6.0, TAN);
            c.fill_rect(14, 25, 3, 2, WHITE);
            neck(&mut c);
            c.polygon(&[(8.0, 11.0), (4.0, 3.0), (11.0, 8.0)], SAND_LIGHT);
            c.polygon(&[(23.0, 11.0), (27.0, 3.0), (20.0, 8.0)], SAND_LIGHT);
            c.polygon(&[(6.0, 7.0), (4.0, 3.0), (8.0, 6.0)], TAN);
            c.polygon(&[(25.0, 7.0), (27.0, 3.0), (23.0, 6.0)], TAN);
            c.ellipse(CX, 14.5, 8.5, 9.0, GREEN_DEEP);
            c.ellipse(CX - 1.0, 13.0, 6.5, 6.0, GREEN);
            face(&mut c);
            c.fill_rect(10, 10, 12, 1, GREEN_DEEP);
        }
    }
    if bust != PortraitBust::Bastion {
        // A nose's shadow.
        c.set(15, 16, TAN);
    }
    c.outlined(OUTLINE)
}

fn dots(c: &mut Canvas, pixels: &[(i32, i32)], color: Rgba) {
    for &(x, y) in pixels {
        c.set(x, y, color);
    }
}

/// Mirrors pixels of the left half of the face onto the right.
fn mirrored(pixels: &[(i32, i32)]) -> Vec<(i32, i32)> {
    pixels.iter().flat_map(|&(x, y)| [(x, y), (31 - x, y)]).collect()
}

/// The expression: eyes, brows and mouth, and what a hard fight leaves on a face.
fn draw_face(c: &mut Canvas, face: PortraitFace, blink: bool) {
    use PortraitFace::*;
    let brow = BARK_DARK;
    // Brows.
    let brows: &[(i32, i32)] = match face {
        Confident => &[(12, 12), (13, 12)],
        Focused => &[(11, 12), (12, 12), (13, 13)],
        Gritting | Bloodied => &[(11, 11), (12, 12), (13, 13)],
        Ouch => &[(11, 11), (12, 10), (13, 11)],
    };
    dots(c, &mirrored(brows), brow);

    // Eyes: the left eye is drawn at x 12-13 and mirrored to 18-19.
    if blink {
        dots(c, &mirrored(&[(12, 15), (13, 15)]), OUTLINE);
    } else {
        match face {
            Confident | Focused => {
                dots(c, &mirrored(&[(12, 14), (13, 14), (12, 15), (13, 15)]), OUTLINE);
                dots(c, &[(12, 14), (18, 14)], WHITE);
            }
            Gritting | Bloodied => dots(c, &mirrored(&[(12, 15), (13, 15), (13, 14)]), OUTLINE),
            Ouch => {
                dots(c, &mirrored(&[(12, 13), (13, 13)]), OUTLINE);
                dots(c, &mirrored(&[(12, 14), (13, 14), (12, 15)]), WHITE);
                dots(c, &mirrored(&[(13, 15)]), OUTLINE);
            }
        }
    }

    // Mouth.
    match face {
        Confident => dots(c, &[(13, 18), (14, 19), (15, 19), (16, 19), (17, 19), (18, 18)], MAROON),
        Focused => dots(c, &[(14, 19), (15, 19), (16, 19), (17, 19)], MAROON),
        Gritting | Bloodied => {
            c.fill_rect(12, 17, 8, 4, OUTLINE);
            c.fill_rect(13, 18, 6, 2, WHITE);
            dots(c, &[(15, 18), (15, 19), (17, 18), (17, 19)], STONE_LIGHT);
        }
        Ouch => {
            dots(
                c,
                &[(15, 17), (16, 17), (14, 18), (17, 18), (14, 19), (17, 19), (15, 20), (16, 20)],
                OUTLINE,
            );
            dots(c, &[(15, 18), (16, 18), (15, 19), (16, 19)], MAROON);
        }
    }

    // Scrapes, blood and sweat.
    match face {
        Gritting => dots(c, &[(20, 16), (21, 17)], RED),
        Bloodied => {
            dots(c, &[(20, 16), (21, 17), (19, 17)], RED);
            dots(c, &[(11, 11), (11, 12), (10, 13), (10, 14), (11, 15)], RED);
            c.set(12, 16, MAROON);
            dots(c, &[(21, 11)], ICE);
            dots(c, &[(21, 12), (21, 13)], SKY);
        }
        Ouch => {
            // Two little lines of shock either side of the head.
            dots(c, &[(5, 9), (6, 10), (26, 9), (25, 10)], WHITE);
        }
        Confident | Focused => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portrait_frame;

    fn pixels(frame: &Canvas) -> Vec<u8> {
        frame.clone().into_rgba()
    }

    #[test]
    fn every_face_and_bust_looks_different() {
        let frames = portraits();
        assert_eq!(frames.len(), PortraitBust::ALL.len() * PortraitFace::ALL.len() * 2);
        for bust in PortraitBust::ALL {
            for (i, a) in PortraitFace::ALL.iter().enumerate() {
                for b in &PortraitFace::ALL[i + 1..] {
                    let (fa, fb) = (portrait_frame(bust, *a, false), portrait_frame(bust, *b, false));
                    assert_ne!(pixels(&frames[fa]), pixels(&frames[fb]), "{bust:?}: {a:?} and {b:?}");
                }
            }
        }
        for face in PortraitFace::ALL {
            let warrior = pixels(&frames[portrait_frame(PortraitBust::Warrior, face, false)]);
            for bust in &PortraitBust::ALL[1..] {
                assert_ne!(warrior, pixels(&frames[portrait_frame(*bust, face, false)]), "{bust:?} {face:?}");
            }
        }
    }

    #[test]
    fn a_blink_closes_the_eyes_except_in_shock() {
        let frames = portraits();
        let bust = PortraitBust::Ranger;
        let open = portrait_frame(bust, PortraitFace::Confident, false);
        let shut = portrait_frame(bust, PortraitFace::Confident, true);
        assert_ne!(pixels(&frames[open]), pixels(&frames[shut]));
        assert_eq!(frames[shut].get(12, 14), frames[shut].get(12, 13), "the lid is down");
        let (ouch, ouch_blink) =
            (portrait_frame(bust, PortraitFace::Ouch, false), portrait_frame(bust, PortraitFace::Ouch, true));
        assert_eq!(pixels(&frames[ouch]), pixels(&frames[ouch_blink]), "a wide-eyed ouch never blinks");
    }

    #[test]
    fn only_the_bloodied_frame_is_cracked() {
        let frames = portraits();
        let bust = PortraitBust::Bastion;
        let crack = |face| frames[portrait_frame(bust, face, false)].get(24, 1);
        assert_eq!(crack(PortraitFace::Bloodied), COAL);
        for face in [PortraitFace::Confident, PortraitFace::Focused, PortraitFace::Gritting] {
            assert_ne!(crack(face), COAL, "{face:?}");
        }
    }
}
