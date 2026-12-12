//! Kumsar's bosses (#193): Akratun, the Scorpion queen; Sinbek, the Tomb
//! guardian, and the beams it sweeps; Sahrak, the Sand serpent, and the
//! sand it spits.

use crate::canvas::Canvas;
use crate::palette::{
    BARK, BARK_DARK, BLUE, CORAL, CREAM, GOLD, MAROON, NAVY, ORANGE, OUTLINE, RED, SAND, SAND_LIGHT, STONE,
    STONE_DARK, TAN, VENOM, WHITE,
};

/// Akratun, the Scorpion queen (32x32), facing right: a great red-brown
/// scorpion low on eight legs, a gold crown on her head, both claws raised
/// and her tail curled high over her back, its sting dripping venom. In
/// her second frame the tail draws back to strike and the claws open.
pub fn scorpion_queen() -> Vec<Canvas> {
    (0..2).map(scorpion_queen_frame).collect()
}

fn scorpion_queen_frame(frame: i32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    let poise = frame as f32;
    // Legs, four a side, under the body.
    for i in 0..4 {
        let x = 9.0 + i as f32 * 4.0;
        canvas.line((x, 22.0), (x - 2.0, 28.0), 1.0, MAROON);
        canvas.line((x + 1.0, 22.0), (x + 2.0, 28.0), 1.0, MAROON);
    }
    // The tail: segments curling up from the rear over the back.
    let tail = [(8.0, 20.0), (5.0, 15.0), (5.0, 10.0), (8.0, 6.0 - poise), (13.0, 5.0 - poise)];
    for pair in tail.windows(2) {
        canvas.line(pair[0], pair[1], 4.0, BARK_DARK);
        canvas.line(pair[0], pair[1], 2.0, RED);
    }
    // The sting, and a drop of venom on it.
    let (sx, sy) = tail[4];
    canvas.line((sx, sy), (sx + 3.0, sy + 3.0), 2.0, CORAL);
    canvas.set((sx + 4.0) as i32, (sy + 5.0) as i32, VENOM);
    // The body: plated segments, a lit back.
    canvas.ellipse(15.0, 20.0, 9.0, 4.5, BARK_DARK);
    canvas.ellipse(15.0, 19.0, 7.5, 3.0, RED);
    for x in [11, 15, 19] {
        canvas.line((x as f32, 16.5), (x as f32, 22.0), 1.0, MAROON);
    }
    // The head, the crown and its eyes.
    canvas.ellipse(24.0, 20.0, 3.5, 3.0, RED);
    canvas.set(25, 19, WHITE);
    canvas.set(26, 19, OUTLINE);
    canvas.fill_rect(22, 15, 5, 2, GOLD);
    for x in [22, 24, 26] {
        canvas.set(x, 14, GOLD);
    }
    canvas.set(24, 15, CORAL);
    // The claws, raised forward, opening as she strikes.
    let open = poise * 1.5;
    for (arm, pincer) in [((26.0, 22.0), (29.0, 17.0)), ((24.0, 23.0), (29.0, 25.0))] {
        canvas.line(arm, pincer, 2.0, BARK_DARK);
        canvas.line(pincer, (pincer.0 + 2.0, pincer.1 - 1.5 - open), 2.0, RED);
        canvas.line(pincer, (pincer.0 + 2.0, pincer.1 + 1.0 + open), 2.0, CORAL);
    }
    canvas.outlined(OUTLINE)
}

/// Sinbek, the Tomb guardian (32x32), facing right: a sandstone sphinx
/// risen on its forelegs, a striped gold and blue headdress framing a
/// stern stone face, cracks across its flank. Its eyes glow; in its second
/// frame they blaze and the glow spills down its cheeks.
pub fn tomb_guardian() -> Vec<Canvas> {
    (0..2).map(tomb_guardian_frame).collect()
}

fn tomb_guardian_frame(frame: i32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    // The plinth of sand under it.
    canvas.ellipse(16.0, 28.0, 13.0, 2.5, TAN);
    // The lion body, lying along the ground, haunch raised at the back.
    canvas.ellipse(13.0, 22.0, 10.0, 5.0, TAN);
    canvas.ellipse(13.0, 21.0, 8.5, 3.5, SAND);
    canvas.ellipse(6.0, 20.0, 4.0, 4.5, TAN);
    // Forelegs and paws, out in front.
    canvas.fill_rect(20, 21, 3, 6, TAN);
    canvas.fill_rect(24, 22, 3, 5, SAND);
    canvas.fill_rect(20, 26, 8, 2, SAND_LIGHT);
    // Cracks across its flank.
    canvas.line((9.0, 19.0), (12.0, 23.0), 1.0, BARK);
    canvas.line((12.0, 23.0), (11.0, 25.0), 1.0, BARK);
    canvas.line((15.0, 20.0), (17.0, 22.0), 1.0, BARK);
    // The headdress, flaring to the shoulders, striped gold and blue.
    canvas.polygon(&[(18.0, 6.0), (27.0, 6.0), (29.0, 18.0), (16.0, 18.0)], GOLD);
    for y in [8, 11, 14, 17] {
        canvas.line((16.5, y as f32), (28.5, y as f32), 1.0, BLUE);
    }
    canvas.fill_rect(19, 4, 7, 2, GOLD);
    canvas.set(22, 3, NAVY);
    // The stone face inside it.
    canvas.fill_rect(21, 8, 6, 8, SAND_LIGHT);
    canvas.fill_rect(22, 15, 4, 3, STONE);
    canvas.line((22.5, 13.0), (25.5, 13.0), 1.0, STONE_DARK);
    // The eyes, glowing, and blazing in the second frame.
    let (eye, glow) = if frame == 0 { (ORANGE, GOLD) } else { (WHITE, CREAM) };
    canvas.set(23, 10, eye);
    canvas.set(25, 10, eye);
    if frame == 1 {
        canvas.set(23, 11, glow);
        canvas.set(25, 11, glow);
        canvas.set(24, 9, GOLD);
    }
    canvas.outlined(OUTLINE)
}

/// One of the Tomb guardian's beams (32x8), lying along +x from its eyes:
/// a white-hot core in a band of gold and orange light. It shimmers: the
/// band's edge flickers between the two frames.
pub fn tomb_beam() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut beam = Canvas::new(32, 8);
            for x in 0..32_i32 {
                let flicker = (x / 3 + frame) % 2 == 0;
                for y in 1..7_i32 {
                    let color = match y {
                        3 | 4 => [WHITE[0], WHITE[1], WHITE[2], 240],
                        2 | 5 => [CREAM[0], CREAM[1], CREAM[2], 220],
                        _ => [GOLD[0], GOLD[1], GOLD[2], if flicker { 190 } else { 130 }],
                    };
                    beam.set(x, y, color);
                }
                if flicker {
                    for y in [0, 7] {
                        beam.set(x, y, [ORANGE[0], ORANGE[1], ORANGE[2], 120]);
                    }
                }
            }
            beam
        })
        .collect()
}

/// Sahrak, the Sand serpent (32x32), facing right: a great banded serpent
/// reared out of a spray of sand, its hood spread, gold eyes and fangs.
/// In its second frame its jaws gape to spit and the sand flies higher.
pub fn sand_serpent() -> Vec<Canvas> {
    (0..2).map(sand_serpent_frame).collect()
}

fn sand_serpent_frame(frame: i32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    let gape = frame as f32;
    // The coils at the base, half buried, and the sand thrown up round them.
    canvas.ellipse(16.0, 26.0, 12.0, 4.0, BARK_DARK);
    canvas.ellipse(16.0, 25.0, 10.0, 2.5, BARK);
    canvas.ellipse(16.0, 29.0, 15.0, 2.5, SAND);
    for x in [3, 7, 25, 29] {
        canvas.set(x, (26.0 - gape * 2.0) as i32, SAND_LIGHT);
    }
    // The body rising in an S to the head.
    let spine = [(14.0, 24.0), (11.0, 18.0), (14.0, 12.0), (19.0, 9.0)];
    for pair in spine.windows(2) {
        canvas.line(pair[0], pair[1], 6.0, BARK_DARK);
        canvas.line(pair[0], pair[1], 4.0, TAN);
    }
    // Pale bands across the belly.
    for (x, y) in [(12.0, 20.0), (11.5, 17.0), (12.5, 14.0)] {
        canvas.line((x - 1.5, y), (x + 2.0, y), 1.0, SAND_LIGHT);
    }
    // The hood, spread behind the head.
    canvas.ellipse(18.0, 9.0, 5.0, 6.0, BARK);
    canvas.ellipse(18.0, 9.0, 3.5, 4.5, TAN);
    canvas.set(17, 8, MAROON);
    canvas.set(19, 8, MAROON);
    // The head, jaws shut or gaping, gold eye and fangs.
    canvas.ellipse(23.0, 8.0 - gape * 0.5, 4.0, 2.5, TAN);
    canvas.set(24, (7.0 - gape * 0.5) as i32, GOLD);
    if frame == 0 {
        canvas.line((21.0, 10.0), (27.0, 10.0), 1.0, BARK_DARK);
        canvas.set(26, 11, WHITE);
    } else {
        canvas.polygon(&[(21.0, 9.0), (28.0, 9.0), (27.0, 13.0), (21.0, 11.0)], RED);
        canvas.set(26, 10, WHITE);
        canvas.set(26, 12, WHITE);
        canvas.set(29, 10, SAND_LIGHT);
        canvas.set(30, 11, SAND);
    }
    canvas.outlined(OUTLINE)
}

/// A clot of sand Sahrak spits (8x8): a lump of pale and dark grains.
pub fn sand_spit() -> Vec<Canvas> {
    let mut clot = Canvas::new(8, 8);
    clot.disc(4.0, 4.0, 2.6, TAN);
    clot.disc(3.5, 3.5, 1.6, SAND);
    clot.set(3, 3, SAND_LIGHT);
    clot.set(5, 5, BARK);
    clot.set(1, 4, SAND);
    clot.set(6, 2, SAND_LIGHT);
    vec![clot.outlined(OUTLINE)]
}
