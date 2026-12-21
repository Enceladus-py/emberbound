//! Run variety: the icons of the newer kut, drawn like the first ones
//! (outlined parts on a 24x24 canvas, lit from the top-left). `icons::icon`
//! finishes and centres them.

use super::draw::{FIRE, arc, ember, flame, heart, layer, paint, rotated_cw, sparkle, stack, sword};
use crate::canvas::Canvas;
use crate::palette::*;
use std::f32::consts::{PI, TAU};

/// A goblet brimming with dark blood, a drop running down its side.
pub(super) fn chalice() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let cup = layer(|c| {
        c.polygon(&[(5.0, 5.0), (19.0, 5.0), (17.0, 11.0), (14.0, 13.5), (10.0, 13.5), (7.0, 11.0)], GOLD);
        c.fill_rect(11, 13, 2, 5, GOLD);
        c.ellipse(12.0, 19.5, 5.0, 1.8, GOLD);
    })
    .bevel(GOLD, CREAM, ORANGE, 1, 1);
    stack(&mut icon, &cup);
    let blood = layer(|c| {
        c.ellipse(12.0, 5.5, 6.6, 1.6, RED);
        c.fill_rect(8, 5, 6, 1, CORAL);
        c.fill_rect(7, 6, 1, 4, RED);
        c.disc(7.5, 10.5, 1.2, RED);
        c.set(13, 6, MAROON);
        c.set(15, 6, MAROON);
    });
    icon.blit(&blood, 0, 0);
    let gems = layer(|c| {
        c.set(12, 8, RED);
        c.set(15, 8, SKY);
        c.set(9, 8, SKY);
    });
    icon.blit(&gems, 0, 0);
    icon
}

/// A headsman's axe, its broad crescent blade gleaming.
pub(super) fn axe() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let haft = layer(|c| c.line((6.0, 19.0), (17.0, 4.0), 2.4, BARK)).bevel(BARK, TAN, BARK_DARK, 1, 1);
    stack(&mut icon, &haft);
    let head = layer(|c| {
        paint(c, |x, y| {
            let (dx, dy) = (x - 12.5, y - 9.5);
            let inside = dx.hypot(dy * 0.85) <= 7.4 && dx - dy * 0.3 > 1.0;
            inside.then_some(STEEL)
        });
    })
    .bevel(STEEL, WHITE, STONE_LIGHT, 1, 2);
    stack(&mut icon, &head);
    let shine = layer(|c| {
        arc(c, 12.5, 9.5, 7.4, 1.6, -1.2, 2.2, &[WHITE, CREAM], 1.0);
        sparkle(c, 19, 5, 2);
    });
    icon.blit_inside(&shine, 0, 0);
    icon
}

/// A sword whose blade burns with tall flames.
pub(super) fn burning_blade() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let blade = layer(|c| sword(c, 5, 17, 8));
    stack(&mut icon, &blade);
    // Flames lick up off the blade's upper edge.
    let fire = layer(|c| {
        for (x, y, h) in [(8.5, 12.0, 5.5), (11.5, 9.5, 7.0), (14.5, 7.0, 5.0)] {
            flame(c, x, y, h, 2.3, -0.15, &FIRE[..3]);
        }
    });
    stack(&mut icon, &fire);
    let embers = layer(|c| {
        c.set(4, 9, ORANGE);
        c.set(19, 12, ORANGE);
        c.set(18, 16, GOLD);
    });
    icon.blit(&embers, 0, 0);
    icon
}

/// A long fang of ice, frost glittering off it.
pub(super) fn frost_fang() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let fang = layer(|c| {
        c.polygon(&[(7.0, 3.0), (17.0, 3.0), (15.5, 9.0), (12.5, 21.5), (11.0, 21.0), (8.5, 9.0)], ICE);
    })
    .bevel(ICE, FROST, SKY, 1, 2);
    stack(&mut icon, &fang);
    let gum = layer(|c| {
        c.fill_rect(5, 2, 14, 3, BLUE);
        c.fill_rect(5, 2, 14, 1, SKY);
    });
    stack(&mut icon, &gum);
    let glints = layer(|c| {
        c.line((10.0, 6.0), (11.5, 16.0), 1.0, WHITE);
        sparkle(c, 4, 12, 2);
        sparkle(c, 19, 16, 2);
        c.set(18, 9, FROST);
    });
    icon.blit(&glints, 0, 0);
    icon
}

/// A ring of embers circling a small flame.
pub(super) fn halo() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let trail = layer(|c| arc(c, 12.0, 12.0, 9.0, 1.6, 0.0, TAU - 0.01, &[alpha_of(ORANGE, 150)], 1.0));
    icon.blit(&trail, 0, 0);
    let core = layer(|c| flame(c, 12.0, 15.5, 7.5, 2.6, 0.0, &FIRE));
    stack(&mut icon, &core);
    let embers = layer(|c| {
        for i in 0..5 {
            let angle = -PI / 2.0 + i as f32 * TAU / 5.0;
            ember(c, 12.0 + 8.6 * angle.cos(), 12.0 + 8.6 * angle.sin(), 2.0);
        }
    });
    stack(&mut icon, &embers);
    icon
}

/// A falling star trailing fire, diving down to the left.
pub(super) fn falling_star() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let tail = layer(|c| {
        c.line((20.0, 3.0), (10.0, 13.0), 6.0, RED);
        c.line((20.0, 3.0), (10.0, 13.0), 4.0, ORANGE);
        c.line((19.0, 4.0), (10.0, 13.0), 2.0, GOLD);
    });
    stack(&mut icon, &tail);
    let star = layer(|c| {
        let (cx, cy) = (8.0, 15.5);
        let points: Vec<(f32, f32)> = (0..10)
            .map(|i| {
                let r = if i % 2 == 0 { 6.0 } else { 2.6 };
                let a = -PI / 2.0 + i as f32 * PI / 5.0;
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        c.polygon(&points, GOLD);
    })
    .bevel(GOLD, CREAM, ORANGE, 1, 1);
    stack(&mut icon, &star);
    icon.set(7, 14, WHITE);
    icon
}

/// Three raking claw marks, still red.
pub(super) fn claw_marks() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    for (i, dx) in [-5.0f32, 0.0, 5.0].into_iter().enumerate() {
        let lift = if i == 1 { -1.5 } else { 0.0 };
        let mark = layer(|c| {
            paint(c, |x, y| {
                let t = (y - 3.0 - lift) / 17.0;
                if !(0.0..=1.0).contains(&t) {
                    return None;
                }
                let centre = 12.0 + dx + 4.0 * (t - 0.5) * (t - 0.5) * 4.0 - 4.0 * t + 2.0;
                let half = 1.9 * (t * PI).sin();
                ((x - centre).abs() <= half).then_some(RED)
            });
        })
        .bevel(RED, CORAL, MAROON, 1, 1);
        stack(&mut icon, &mark);
    }
    icon
}

/// A dragon's scale pierced through by a spear.
pub(super) fn pierced_scale() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let scale = layer(|c| {
        c.ellipse(11.0, 10.5, 7.5, 6.5, CORAL);
        c.polygon(&[(4.0, 12.0), (18.0, 12.0), (11.0, 21.5)], CORAL);
    })
    .bevel(CORAL, SKIN, RED, 1, 2);
    let mut scale = scale;
    scale.line((11.0, 6.0), (11.0, 18.0), 1.0, RED);
    stack(&mut icon, &scale);
    let shaft = layer(|c| c.line((3.0, 21.0), (16.0, 8.0), 2.0, BARK)).bevel(BARK, TAN, BARK_DARK, 1, 1);
    stack(&mut icon, &shaft);
    let head = layer(|c| {
        c.polygon(&[(15.0, 6.5), (21.0, 3.0), (17.5, 9.0)], STEEL);
        c.polygon(&[(14.0, 7.5), (15.0, 6.5), (17.5, 9.0), (16.5, 10.0)], GOLD);
    })
    .bevel(STEEL, WHITE, STONE_LIGHT, 1, 1);
    stack(&mut icon, &head);
    icon
}

/// A round buckler of glowing embers with a flame at its boss.
pub(super) fn ember_shield() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let rim = layer(|c| c.disc(12.0, 12.5, 9.5, RED)).bevel(RED, CORAL, MAROON, 1, 2);
    stack(&mut icon, &rim);
    let face = layer(|c| {
        c.disc(12.0, 12.5, 7.4, ORANGE);
        c.disc(11.4, 11.9, 5.6, GOLD);
        for i in 0..8 {
            let a = i as f32 * TAU / 8.0;
            c.set((12.0 + 8.5 * a.cos()) as i32, (12.5 + 8.5 * a.sin()) as i32, GOLD);
        }
    });
    icon.blit_inside(&face, 0, 0);
    let fire = layer(|c| flame(c, 12.0, 16.5, 9.0, 3.2, 0.0, &FIRE));
    stack(&mut icon, &fire);
    icon
}

/// A forked bolt of lightning between two sparks.
pub(super) fn lightning() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let bolt = layer(|c| {
        c.polygon(
            &[(14.0, 2.0), (6.0, 12.5), (11.0, 12.5), (8.0, 21.5), (18.5, 9.5), (13.0, 9.5), (17.0, 2.0)],
            GOLD,
        );
    })
    .bevel(GOLD, CREAM, ORANGE, 1, 1);
    stack(&mut icon, &bolt);
    let fork = layer(|c| {
        c.line((15.0, 13.0), (20.5, 16.0), 1.0, SKY);
        c.line((20.5, 16.0), (19.5, 20.0), 1.0, SKY);
        sparkle(c, 20, 20, 1);
        sparkle(c, 4, 4, 2);
    });
    icon.blit(&fork, 0, 0);
    icon
}

/// A heart under a rising golden arrow: a level gained, health regained.
pub(super) fn heart_arrow() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let love = layer(|c| heart(c, 12.0, 15.0, 6.0, 6.2, RED)).bevel(RED, CORAL, MAROON, 1, 1);
    stack(&mut icon, &love);
    let arrow = layer(|c| {
        c.polygon(
            &[(12.0, 1.5), (18.0, 7.5), (14.0, 7.5), (14.0, 12.0), (10.0, 12.0), (10.0, 7.5), (6.0, 7.5)],
            GOLD,
        );
    })
    .bevel(GOLD, CREAM, ORANGE, 1, 1);
    stack(&mut icon, &arrow);
    icon.set(9, 14, WHITE);
    icon
}

/// A ram's curling horn.
pub(super) fn ram_horn() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let horn = layer(|c| {
        // An inward spiral: the band thins as it winds to its tip.
        for i in 0..90 {
            let t = i as f32 / 90.0;
            let a = -PI * 0.9 + t * PI * 2.1;
            let r = 9.0 - t * 6.0;
            let (x, y) = (12.0 + r * a.cos(), 12.5 + r * a.sin());
            c.disc(x, y, 3.4 - t * 2.2, SAND);
        }
    })
    .bevel(SAND, SAND_LIGHT, TAN, 1, 2);
    let mut horn = horn;
    // Ridges across the band.
    for i in 1..8 {
        let a = -PI * 0.9 + i as f32 / 8.0 * PI * 1.7;
        let r = 9.0 - i as f32 / 8.0 * 4.6;
        let (x, y) = (12.0 + r * a.cos(), 12.5 + r * a.sin());
        let (ox, oy) = (a.cos() * 2.0, a.sin() * 2.0);
        horn.line((x - ox, y - oy), (x + ox * 0.5, y + oy * 0.5), 1.0, TAN);
    }
    stack(&mut icon, &horn);
    icon
}

/// A falcon's foot: three toes, each ending in a great hooked talon.
pub(super) fn talon() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let ankle = (12.0, 8.0);
    let tips = [(-1.0f32, (5.5f32, 13.5f32)), (1.0, (12.5, 14.5)), (1.0, (18.5, 13.5))];
    let foot = layer(|c| {
        c.line((12.0, 3.5), ankle, 3.6, SAND);
        for (_, tip) in tips {
            c.line(ankle, tip, 3.0, SAND);
        }
    })
    .bevel(SAND, SAND_LIGHT, TAN, 1, 1);
    let mut foot = foot;
    for y in [3, 5] {
        foot.line((11.0, y as f32), (13.0, y as f32 + 0.5), 1.0, TAN);
    }
    stack(&mut icon, &foot);
    for (side, (x, y)) in tips {
        let claw = layer(|c| {
            let hook =
                [(x, y), (x + side * 1.8, y + 2.6), (x + side * 1.4, y + 5.2), (x - side * 0.4, y + 6.8)];
            for (i, pair) in hook.windows(2).enumerate() {
                c.line(pair[0], pair[1], 2.6 - i as f32 * 0.6, STONE_DARK);
            }
        })
        .bevel(STONE_DARK, STONE_LIGHT, COAL, 1, 1);
        stack(&mut icon, &claw);
    }
    icon
}

/// A smith's anvil, sparks flying off it.
pub(super) fn anvil() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let body = layer(|c| {
        c.polygon(
            &[
                (2.0, 8.0),
                (20.0, 8.0),
                (21.5, 9.5),
                (17.0, 12.0),
                (15.0, 12.0),
                (15.0, 16.0),
                (19.0, 20.5),
                (5.0, 20.5),
                (9.0, 16.0),
                (9.0, 12.0),
                (6.0, 12.0),
            ],
            STONE,
        );
    })
    .bevel(STONE, STONE_LIGHT, STONE_DARK, 1, 2);
    stack(&mut icon, &body);
    let sparks = layer(|c| {
        sparkle(c, 12, 4, 2);
        c.set(6, 3, GOLD);
        c.set(18, 4, ORANGE);
        c.set(16, 2, GOLD);
    });
    icon.blit(&sparks, 0, 0);
    icon
}

/// A dagger over a great drop of blood: an oath sworn in it.
pub(super) fn oath_dagger() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let drop = layer(|c| {
        c.disc(12.0, 15.0, 6.0, RED);
        c.polygon(&[(6.6, 13.5), (17.4, 13.5), (12.0, 3.5)], RED);
    })
    .bevel(RED, CORAL, MAROON, 1, 2);
    stack(&mut icon, &drop);
    let blade = layer(|c| {
        c.polygon(&[(3.0, 21.0), (16.0, 8.0), (18.0, 6.0), (17.0, 9.0), (4.5, 21.5)], STEEL);
        c.line((15.0, 12.0), (20.0, 17.0), 1.6, GOLD);
        c.line((18.0, 15.0), (21.5, 18.5), 1.8, BARK);
    });
    let blade = rotated_cw(&rotated_cw(&rotated_cw(&blade)));
    stack(&mut icon, &blade);
    icon
}

/// A whirlwind funnel, widest at the top.
pub(super) fn whirlwind() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    for (i, (cy, half)) in
        [(4.0, 9.0), (8.5, 7.0), (12.5, 5.2), (16.5, 3.6), (20.0, 2.2)].into_iter().enumerate()
    {
        let shift = if i % 2 == 0 { 0.0 } else { 1.0 };
        let band = layer(|c| {
            c.ellipse(12.0 + shift, cy, half, 1.6, SKY);
            c.ellipse(12.0 + shift, cy - 0.6, half - 1.0, 0.8, FROST);
        })
        .bevel(SKY, FROST, BLUE, 1, 1);
        stack(&mut icon, &band);
    }
    icon
}

/// Gusts of wind curling at their ends.
pub(super) fn gust() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let gusts = layer(|c| {
        for (y, x0, x1, curl) in [(6.0, 2.0, 15.0, 3.0), (12.0, 4.0, 19.0, 2.6), (18.0, 2.0, 13.0, 2.4)] {
            c.line((x0, y), (x1, y), 2.2, FROST);
            arc(c, x1, y - curl, curl + 1.0, 2.2, PI * 0.45, PI * 1.35, &[FROST], 1.0);
        }
    })
    .bevel(FROST, WHITE, ICE, 1, 1);
    stack(&mut icon, &gusts);
    icon
}

/// A young tree holding fast with deep roots.
pub(super) fn roots() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let wood = layer(|c| {
        c.line((12.0, 8.0), (12.0, 16.0), 3.0, BARK);
        for (to, w) in [((4.0, 20.0), 2.2), ((9.0, 21.0), 1.8), ((15.0, 21.0), 1.8), ((20.0, 19.5), 2.2)] {
            c.line((12.0, 15.0), to, w, BARK);
        }
    })
    .bevel(BARK, TAN, BARK_DARK, 1, 1);
    stack(&mut icon, &wood);
    let crown = layer(|c| {
        c.disc(12.0, 7.0, 5.0, GREEN);
        c.disc(7.5, 8.5, 3.2, GREEN);
        c.disc(16.5, 8.5, 3.2, GREEN);
    })
    .bevel(GREEN, LIME, GREEN_DEEP, 1, 1);
    stack(&mut icon, &crown);
    icon
}

/// A small chest spilling embers.
pub(super) fn ember_chest() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let glow = layer(|c| {
        ember(c, 8.0, 9.0, 2.2);
        ember(c, 13.0, 7.5, 2.4);
        ember(c, 17.5, 9.5, 2.0);
    });
    stack(&mut icon, &glow);
    let chest = layer(|c| {
        c.fill_rect(3, 11, 18, 10, BARK);
        c.fill_rect(2, 10, 20, 3, BARK);
    })
    .bevel(BARK, TAN, BARK_DARK, 1, 1);
    let mut chest = chest;
    chest.fill_rect(3, 13, 18, 1, BARK_DARK);
    for x in [6, 17] {
        chest.fill_rect(x, 10, 2, 11, GOLD);
    }
    chest.fill_rect(11, 14, 2, 3, GOLD);
    chest.set(11, 15, COAL);
    stack(&mut icon, &chest);
    let spark = layer(|c| sparkle(c, 19, 3, 2));
    icon.blit(&spark, 0, 0);
    icon
}

/// A dragon's egg, scaled, a warm light glowing through a crack.
pub(super) fn dragon_egg() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let shell = layer(|c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x - 12.0) / 7.0, (y - 13.0) / 9.0);
            let squash = if dy < 0.0 { 1.0 + dy * 0.25 } else { 1.0 };
            (dx * dx / (squash * squash) + dy * dy <= 1.0).then_some(GREEN)
        });
    })
    .bevel(GREEN, LIME, GREEN_DEEP, 1, 2);
    let mut shell = shell;
    for (cx, cy) in [(9.0, 9.0), (14.0, 11.0), (10.0, 15.0), (15.0, 17.0)] {
        shell.line((cx - 1.5, cy), (cx, cy + 1.5), 1.0, GREEN_DEEP);
        shell.line((cx, cy + 1.5), (cx + 1.5, cy), 1.0, GREEN_DEEP);
    }
    stack(&mut icon, &shell);
    let crack = layer(|c| {
        let path = [(6.0, 12.0), (9.0, 13.5), (11.0, 11.5), (13.5, 14.0), (16.0, 12.0), (18.5, 13.5)];
        for pair in path.windows(2) {
            c.line(pair[0], pair[1], 1.6, ORANGE);
            c.line(pair[0], pair[1], 1.0, GOLD);
        }
    });
    icon.blit_inside(&crack, 0, 0);
    icon
}

/// A great gout of fire blown to the right.
pub(super) fn fire_breath() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    // Flames drawn pointing up, turned to blow rightwards.
    let blast = rotated_cw(&layer(|c| {
        flame(c, 12.0, 21.5, 19.0, 7.5, 0.0, &FIRE);
        flame(c, 6.5, 17.0, 9.0, 2.8, -0.3, &FIRE[..3]);
        flame(c, 17.5, 17.0, 9.0, 2.8, 0.3, &FIRE[..3]);
    }));
    stack(&mut icon, &blast);
    icon
}

/// A heart borne up on two white wings.
pub(super) fn winged_heart() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    for side in [-1.0f32, 1.0] {
        let wing = layer(|c| {
            for (i, (len, lift)) in [(5.5, 6.0), (5.0, 3.5), (4.0, 1.0)].into_iter().enumerate() {
                let root = (12.0 + side * 3.0, 11.0 + i as f32 * 2.0);
                c.line(root, (12.0 + side * (3.0 + len), root.1 - lift), 2.6, WHITE);
            }
        })
        .bevel(WHITE, WHITE, STEEL, 1, 1);
        stack(&mut icon, &wing);
    }
    let love = layer(|c| heart(c, 12.0, 13.5, 4.8, 5.2, RED)).bevel(RED, CORAL, MAROON, 1, 1);
    stack(&mut icon, &love);
    let glow = layer(|c| {
        sparkle(c, 12, 3, 2);
        c.set(10, 12, WHITE);
    });
    icon.blit(&glow, 0, 0);
    icon
}

/// A dark storm cloud, a forked bolt of pale lightning striking below it.
pub(super) fn thunderhead() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let bolt = layer(|c| {
        c.polygon(
            &[(13.5, 8.0), (7.5, 16.5), (11.0, 16.5), (9.0, 21.0), (17.0, 14.5), (13.0, 14.5), (16.0, 8.0)],
            FROST,
        );
    })
    .bevel(FROST, WHITE, SKY, 1, 1);
    stack(&mut icon, &bolt);
    let fork = layer(|c| {
        c.line((15.0, 15.5), (19.0, 18.0), 1.0, ICE);
        c.line((19.0, 18.0), (18.5, 20.5), 1.0, ICE);
    });
    icon.blit(&fork, 0, 0);
    let cloud = layer(|c| {
        c.ellipse(12.0, 8.0, 9.5, 2.6, STONE);
        c.disc(7.5, 6.5, 3.2, STONE);
        c.disc(12.5, 5.5, 3.6, STONE);
        c.disc(17.0, 6.8, 2.8, STONE);
    })
    .bevel(STONE, STONE_LIGHT, STONE_DARK, 1, 2);
    stack(&mut icon, &cloud);
    let shade = layer(|c| {
        c.fill_rect(5, 9, 14, 1, NAVY);
        c.set(9, 8, STONE_DARK);
        c.set(15, 8, STONE_DARK);
    });
    icon.blit(&shade, 0, 0);
    icon
}

/// A small six-pointed star of ice in a ring of frost, with shards on the
/// ring.
pub(super) fn frost_nova() -> Canvas {
    let mut icon = Canvas::new(24, 24);
    let ring =
        layer(|c| arc(c, 12.0, 12.0, 10.0, 2.0, 0.0, TAU - 0.01, &[ICE], 1.0)).bevel(ICE, FROST, SKY, 1, 1);
    stack(&mut icon, &ring);
    let shards = layer(|c| {
        for k in 0..4 {
            let angle = PI / 4.0 + k as f32 * PI / 2.0;
            let (cos, sin) = (angle.cos(), angle.sin());
            c.line((12.0 + 8.5 * cos, 12.0 + 8.5 * sin), (12.0 + 11.0 * cos, 12.0 + 11.0 * sin), 1.6, FROST);
        }
    });
    icon.blit(&shards, 0, 0);
    let star = layer(|c| {
        for k in 0..3 {
            let angle = PI / 2.0 + k as f32 * PI / 3.0;
            let (cos, sin) = (angle.cos() * 5.0, angle.sin() * 5.0);
            c.line((12.0 - cos, 12.0 - sin), (12.0 + cos, 12.0 + sin), 1.6, ICE);
        }
        c.disc(12.0, 12.0, 1.6, ICE);
    })
    .bevel(ICE, FROST, SKY, 1, 1);
    stack(&mut icon, &star);
    icon.set(11, 11, WHITE);
    icon.set(12, 7, WHITE);
    icon
}

/// `color` at a given opacity.
fn alpha_of(color: crate::canvas::Rgba, a: u8) -> crate::canvas::Rgba {
    [color[0], color[1], color[2], a]
}
