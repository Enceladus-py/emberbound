//! Yedra, Sazkara's Hydra (#194): its body, the heads it fights with, and
//! what is left of a head once it is cut.

use crate::canvas::Canvas;
use crate::palette::{
    BLUE, GRASS_SHADE, GREEN, GREEN_DEEP, LIME, NAVY, OUTLINE, SAND, SKY, TAN, VENOM, outlined_art,
};

/// The Hydra's body (32x32): a great scaled mound of dark green rising out
/// of black water, three neck roots reaching up from its back (its heads
/// sway on their own, closer to the hero) and a pale belly at the
/// waterline. It heaves as it breathes: the mound rises in its second
/// frame and the ripples round it spread.
pub fn body() -> Vec<Canvas> {
    (0..2).map(|frame| body_frame(frame as f32)).collect()
}

fn body_frame(heave: f32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    // Black water and its ripples round the body.
    canvas.ellipse(16.0, 27.0, 14.0 + heave, 4.0, NAVY);
    canvas.ellipse(16.0, 27.0, 11.0 + heave, 2.5, BLUE);
    canvas.line((4.0 - heave, 27.0), (8.0 - heave, 27.0), 1.0, SKY);
    canvas.line((24.0 + heave, 28.0), (28.0 + heave, 28.0), 1.0, SKY);
    // The neck roots, behind the mound.
    for (from, to) in [((11.0, 16.0), (7.0, 6.0)), ((16.0, 14.0), (16.0, 4.0)), ((21.0, 16.0), (25.0, 6.0))] {
        canvas.line(from, (to.0, to.1 - heave), 4.0, GREEN_DEEP);
        canvas.line(from, (to.0, to.1 - heave), 2.0, GREEN);
    }
    // The mound, its lit back and its belly at the waterline.
    let top = 20.0 - heave;
    canvas.ellipse(16.0, top, 12.0, 8.0, GREEN_DEEP);
    canvas.ellipse(15.0, top - 2.0, 9.0, 5.0, GREEN);
    canvas.ellipse(16.0, top + 5.0, 8.0, 2.0, TAN);
    canvas.line((10.0, top + 5.0), (22.0, top + 5.0), 1.0, SAND);
    // Rows of scales on its back.
    for row in 0..3 {
        let y = (top - 4.0 + row as f32 * 3.0) as i32;
        for x in (8 + row * 2..24 - row).step_by(3) {
            canvas.set(x, y, GRASS_SHADE);
        }
    }
    // A glint of slime on its back.
    canvas.set(12, (top - 4.0) as i32, LIME);
    canvas.set(13, (top - 5.0) as i32, VENOM);
    canvas.outlined(OUTLINE)
}

/// One of the Hydra's heads (16x16), facing right on its long neck: a
/// green serpent's head with a gold eye, the neck curling down to the
/// left. Its jaws gape in its second frame, showing a red maw and fangs.
pub fn head() -> Vec<Canvas> {
    const SHUT: [&str; 16] = [
        "................",
        "................",
        "........gggg....",
        ".......gGGGGgg..",
        "......gGGyGGGLg.",
        "......gGGkGGLLLg",
        ".....gGGGGGGGGLg",
        ".....gGlllllwwg.",
        "....gGggggggggg.",
        "...gGGg.........",
        "..gGGg..........",
        "..gGg...........",
        ".gGGg...........",
        ".gGg............",
        ".gGg............",
        "................",
    ];
    const GAPING: [&str; 16] = [
        "................",
        "........gggg....",
        ".......gGGGGgg..",
        "......gGGyGGGLg.",
        "......gGGkGGLLLg",
        ".....gGGGGGGwgg.",
        ".....gGGrrrr....",
        ".....gGrrmrr....",
        ".....gGrrrrw....",
        "....gGglllllwg..",
        "...gGGgggggggg..",
        "..gGGg..........",
        "..gGg...........",
        ".gGGg...........",
        ".gGg............",
        "................",
    ];
    vec![outlined_art(&SHUT), outlined_art(&GAPING)]
}

/// What is left of a cut head (16x16): the neck's raw stump, red where it
/// was cut. It bleeds in its second frame. Unless it is burned shut, a new
/// head grows from it.
pub fn stump() -> Vec<Canvas> {
    const RAW: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....mmrrm......",
        "....mRrrRrm.....",
        "....gmrrrmg.....",
        "....gGGGGGg.....",
        "...gGGlGGGg.....",
        "...gGGGlGGg.....",
        "..gGGGGGGGGg....",
        "..ggggggggggg...",
        "................",
    ];
    const BLEEDING: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".......r........",
        ".....mrRrm......",
        "....mRrrrrm.....",
        "....gmrrrmr.....",
        "....gGGGGGr.....",
        "...gGGlGGGg.....",
        "...gGGGlGGg.....",
        "..gGGGGGGGGg....",
        "..ggggggggggg...",
        "................",
    ];
    vec![outlined_art(&RAW), outlined_art(&BLEEDING)]
}

/// A stump burned shut (16x16): charred black and grey, a last ember
/// glowing in the scar. No head grows from it again.
pub fn scar() -> Vec<Canvas> {
    const SEARED: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....kk1k.......",
        "....k1OkO1k.....",
        "....gk1k1kg.....",
        "....gGkGGGg.....",
        "...gGGlGkGg.....",
        "...gGGGlGGg.....",
        "..gGGGGGGGGg....",
        "..ggggggggggg...",
        "................",
    ];
    vec![outlined_art(&SEARED)]
}
