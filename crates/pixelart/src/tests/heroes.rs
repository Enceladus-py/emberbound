//! Hero sheets: strike poses, outfits and the eight facings.

use super::*;

/// Every hero look has a strike pose of its own, and it shows the blow:
/// it differs from the look's idle frame.
#[test]
fn every_hero_look_has_its_own_strike_pose() {
    use SpriteId::*;
    let looks = [
        (HeroIdle, HeroStrike),
        (HeroIdleGreatsword, HeroStrikeGreatsword),
        (HeroIdleSpear, HeroStrikeSpear),
        (HeroIdleRanger, HeroStrikeRanger),
        (HeroIdleRangerCrossbow, HeroStrikeRangerCrossbow),
        (HeroIdleRangerGlaive, HeroStrikeRangerGlaive),
        (HeroIdleEmberseer, HeroStrikeEmberseer),
        (HeroIdleEmberseerTome, HeroStrikeEmberseerTome),
        (HeroIdleEmberseerRod, HeroStrikeEmberseerRod),
        (HeroIdleDuelist, HeroStrikeDuelist),
        (HeroIdleDuelistKatana, HeroStrikeDuelistKatana),
        (HeroIdleDuelistKnives, HeroStrikeDuelistKnives),
        (HeroIdleBastion, HeroStrikeBastion),
        (HeroIdleBastionHammer, HeroStrikeBastionHammer),
        (HeroIdleBastionHalberd, HeroStrikeBastionHalberd),
        (HeroIdleWyrmcaller, HeroStrikeWyrmcaller),
        (HeroIdleWyrmcallerWhistle, HeroStrikeWyrmcallerWhistle),
        (HeroIdleWyrmcallerFlail, HeroStrikeWyrmcallerFlail),
    ];
    let idles = SpriteId::ALL.iter().filter(|id| format!("{id:?}").starts_with("HeroIdle")).count();
    assert_eq!(idles, looks.len(), "a hero look without a strike pose");
    for (idle, strike) in looks {
        // One strike frame a facing for a look drawn once; a sheet drawn
        // from every side plays wind-up, swing and follow-through.
        let per_facing = if facings(strike) > 1 { 3 } else { 1 };
        assert_eq!(sheet(strike).frames.len(), per_facing * facings(strike), "{strike:?}");
        assert_ne!(sheet(strike).frames[0], sheet(idle).frames[0], "{strike:?} looks idle");
    }
}

/// The sheets the hero who wears `outfit` is drawn in: every sheet
/// an outfit can redraw that is theirs.
fn wearers_sheets(outfit: Outfit) -> Vec<SpriteId> {
    let wearer = sheets::wearer(outfit);
    SpriteId::ALL
        .into_iter()
        .filter(|&id| sheets::drawn_by(id).is_some_and(|(_, who)| who == wearer))
        .chain(
            (wearer == sheets::Wearer::Tozgun)
                .then_some([
                    SpriteId::HeroTumbleRanger,
                    SpriteId::HeroTumbleRangerCrossbow,
                    SpriteId::HeroTumbleRangerGlaive,
                ])
                .into_iter()
                .flatten(),
        )
        .collect()
}

/// Each outfit is drawn for exactly its hero's sheets, frame for frame
/// as the hero's own look: the same size, count and so order of
/// facings.
#[test]
fn outfits_cover_exactly_their_heros_sheets() {
    for outfit in Outfit::ALL {
        let theirs = wearers_sheets(outfit);
        assert!(theirs.len() >= 9, "{outfit:?}");
        for id in SpriteId::ALL {
            match outfit_sheet(id, outfit) {
                Some(dressed) => {
                    assert!(theirs.contains(&id), "{outfit:?} drawn for {id:?}");
                    let own = sheet(id);
                    assert_eq!(
                        (dressed.frame_width, dressed.frame_height, dressed.frames.len()),
                        (own.frame_width, own.frame_height, own.frames.len()),
                        "{outfit:?} {id:?}"
                    );
                }
                None => assert!(!theirs.contains(&id), "{outfit:?} missing for {id:?}"),
            }
        }
    }
}

/// Every frame of an outfit looks unlike the hero's own look's frame
/// and their other outfits', from every side and in every move.
#[test]
fn each_outfit_differs_from_the_own_look_and_the_others() {
    for outfit in Outfit::ALL {
        for id in wearers_sheets(outfit) {
            let own = sheet(id);
            let dressed = outfit_sheet(id, outfit).unwrap();
            let siblings: Vec<(Outfit, SpriteSheet)> = Outfit::ALL
                .into_iter()
                .filter(|&other| other != outfit && sheets::wearer(other) == sheets::wearer(outfit))
                .map(|other| (other, outfit_sheet(id, other).unwrap()))
                .collect();
            for (i, frame) in own.frames.iter().enumerate() {
                assert_ne!(&dressed.frames[i], frame, "{outfit:?} {id:?} frame {i} looks like the own look");
                for (other, theirs) in &siblings {
                    assert_ne!(
                        dressed.frames[i], theirs.frames[i],
                        "{outfit:?} {id:?} frame {i} looks like {other:?}"
                    );
                }
            }
        }
    }
}

/// An outfit takes the world's finish like his own look: no dark outline
/// round its shape.
#[test]
fn outfits_are_finished_like_the_own_look() {
    for outfit in Outfit::ALL {
        for id in wearers_sheets(outfit) {
            let dressed = outfit_sheet(id, outfit).unwrap();
            let (w, h) = (dressed.frame_width as i32, dressed.frame_height as i32);
            for pixels in &dressed.frames {
                let alpha = |x: i32, y: i32| {
                    if x < 0 || y < 0 || x >= w || y >= h {
                        0
                    } else {
                        pixels[((y * w + x) * 4 + 3) as usize]
                    }
                };
                for y in 0..h {
                    for x in 0..w {
                        let i = ((y * w + x) * 4) as usize;
                        let color = [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]];
                        let rim = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|(dx, dy)| alpha(x + dx, y + dy) == 0);
                        if color[3] > 0 && rim {
                            assert_ne!(color, palette::OUTLINE, "{outfit:?} {id:?} at {x},{y}");
                        }
                    }
                }
            }
        }
    }
}

/// Where the eyes are in `frame` (16 wide): dark pixels in a row of the face
/// with skin beside them.
fn eyes(frame: &[u8]) -> Vec<(usize, usize)> {
    let at = |x: usize, y: usize| <[u8; 4]>::try_from(&frame[(y * 16 + x) * 4..][..4]).unwrap();
    let dark = |[r, g, b, a]: [u8; 4]| a == 255 && u32::from(r) + u32::from(g) + u32::from(b) < 200;
    (3..7)
        .flat_map(|y| (5..11).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            dark(at(x, y)) && (at(x - 1, y) == crate::palette::SKIN || at(x + 1, y) == crate::palette::SKIN)
        })
        .collect()
}

/// Every hero look standing: their own and each outfit, with each weapon.
fn standing() -> Vec<(String, crate::SpriteSheet)> {
    let idles = SpriteId::ALL.into_iter().filter(|&id| format!("{id:?}").starts_with("HeroIdle"));
    idles
        .flat_map(|id| {
            let worn = crate::Outfit::ALL.into_iter().filter_map(move |outfit| {
                Some((format!("{id:?} in {outfit:?}"), crate::outfit_sheet(id, outfit)?))
            });
            std::iter::once((format!("{id:?}"), sheet(id))).chain(worn)
        })
        .collect()
}

/// A hero standing keeps their eyes where they are from every side, and all
/// of the face round them: only the shoulders and the cloth breathe.
#[test]
fn the_face_keeps_still_as_a_hero_breathes() {
    let looks = standing();
    assert_eq!(looks.len(), 18 + 13 * 3);
    for (name, look) in &looks {
        let per = look.frames.len() / FACINGS;
        for (side, cycle) in look.frames.chunks(per).enumerate() {
            let rest = eyes(&cycle[0]);
            // Side on and to the front, the bare faces do show eyes.
            if name == "HeroIdle" && [0, 1, 2, 6, 7].contains(&side) {
                assert!(!rest.is_empty(), "{name}: no eyes seen from side {side}");
            }
            let face = |frame: &[u8]| -> Vec<u8> {
                (3..7).flat_map(|y| frame[(y * 16 + 6) * 4..(y * 16 + 10) * 4].to_vec()).collect()
            };
            for (i, frame) in cycle.iter().enumerate() {
                assert_eq!(eyes(frame), rest, "{name}: the eyes move, side {side}, frame {i}");
                if [0, 1, 7].contains(&side) {
                    assert_eq!(
                        face(frame),
                        face(&cycle[0]),
                        "{name}: the face moves, side {side}, frame {i}"
                    );
                }
            }
        }
        // Yet they do breathe.
        assert_ne!(look.frames[0], look.frames[2], "{name} stands frozen");
    }
}

/// The camp's people may glance aside, but never up or down, and both eyes
/// go together, by a pixel, from every side that shows their face.
#[test]
fn the_camps_people_move_their_eyes_as_one() {
    use SpriteId::*;
    // Theirs are drawn in the outline's own dark, as the world lifts it: hair,
    // scarves and the Quartermaster's moustache are not.
    const EYE: [u8; 4] = [0x38, 0x2b, 0x47, 255];
    let eyes = |frame: &[u8]| -> Vec<(usize, usize)> {
        let face = (3..7).flat_map(|y| (0..16).map(move |x| (x, y)));
        face.filter(|&(x, y)| frame[(y * 16 + x) * 4..][..4] == EYE).collect()
    };
    for id in
        [SmithIdle, QuartermasterIdle, AlchemistIdle, TailorIdle, ChroniclerIdle, StorytellerIdle, KeeperIdle]
    {
        let frames = sheet(id).frames;
        for (side, run) in frames.chunks(frames.len() / FACINGS).enumerate() {
            let seen: Vec<_> = run.iter().map(|frame| eyes(frame)).collect();
            // Both to the front, one side on, none from behind.
            let expected = [2, 2, 1, 0, 0, 0, 1, 2][side];
            for now in &seen {
                assert_eq!(now.len(), expected, "{id:?} from side {side}: {now:?}");
                let Some(first) = now.first() else { continue };
                let step = first.0 as i32 - seen[0][0].0 as i32;
                // From one glance to the other is two pixels.
                assert!(step.abs() <= 2, "{id:?} from side {side}: {now:?}");
                let moved: Vec<_> = seen[0].iter().map(|&(x, y)| ((x as i32 + step) as usize, y)).collect();
                assert_eq!(*now, moved, "{id:?} from side {side}");
            }
        }
    }
}

/// A sheet drawn from every side holds the same run of frames for each
/// of the eight facings: every hero's is idle 4 (one breath), walk 4 and strike 3.
#[test]
fn turning_sheets_hold_one_run_per_facing() {
    use SpriteId::*;
    let turning: Vec<SpriteId> = SpriteId::ALL.into_iter().filter(|&id| facings(id) > 1).collect();
    assert!(!turning.is_empty());
    for &id in &turning {
        let frames = sheet(id).frames.len();
        assert_eq!(facings(id), FACINGS, "{id:?}");
        assert_eq!(frames % FACINGS, 0, "{id:?} has {frames} frames");
        let per = frames / FACINGS;
        let name = format!("{id:?}");
        let expected = match () {
            () if name.starts_with("HeroStrike") => 3,
            // A dash, a flinch and a fall.
            () if name.starts_with("HeroDeed") => 12,
            () if name.starts_with("Hero") => 4,
            // The camp's people: at work and talking.
            () if sheets::is_folk(id) => {
                if name.ends_with("Talk") {
                    4
                } else {
                    8
                }
            }
            // A creature's: six of moving, and two of breath or of a blow. The
            // Hydra's heads strike for its body, and the Sand serpent leaps.
            () => {
                assert_eq!(crate::cycle(id, frames), 6, "{id:?}");
                match id {
                    Hydra => 6,
                    SandSerpent => 9,
                    _ => 8,
                }
            }
        };
        assert_eq!(per, expected, "{id:?}");
    }
    for id in [
        HeroIdle,
        HeroWalk,
        HeroStrike,
        HeroIdleGreatsword,
        HeroWalkGreatsword,
        HeroStrikeGreatsword,
        HeroIdleSpear,
        HeroWalkSpear,
        HeroStrikeSpear,
        HeroIdleWyrmcaller,
        HeroWalkWyrmcaller,
        HeroStrikeWyrmcaller,
        HeroIdleWyrmcallerWhistle,
        HeroWalkWyrmcallerWhistle,
        HeroStrikeWyrmcallerWhistle,
        HeroIdleWyrmcallerFlail,
        HeroWalkWyrmcallerFlail,
        HeroStrikeWyrmcallerFlail,
        HeroIdleBastion,
        HeroWalkBastion,
        HeroStrikeBastion,
        HeroIdleBastionHammer,
        HeroWalkBastionHammer,
        HeroStrikeBastionHammer,
        HeroIdleBastionHalberd,
        HeroWalkBastionHalberd,
        HeroStrikeBastionHalberd,
        HeroIdleDuelist,
        HeroWalkDuelist,
        HeroStrikeDuelist,
        HeroIdleDuelistKatana,
        HeroWalkDuelistKatana,
        HeroStrikeDuelistKatana,
        HeroIdleDuelistKnives,
        HeroWalkDuelistKnives,
        HeroStrikeDuelistKnives,
        HeroIdleEmberseer,
        HeroWalkEmberseer,
        HeroStrikeEmberseer,
        HeroIdleEmberseerTome,
        HeroWalkEmberseerTome,
        HeroStrikeEmberseerTome,
        HeroIdleEmberseerRod,
        HeroWalkEmberseerRod,
        HeroStrikeEmberseerRod,
        HeroIdleRanger,
        HeroWalkRanger,
        HeroStrikeRanger,
        HeroIdleRangerCrossbow,
        HeroWalkRangerCrossbow,
        HeroStrikeRangerCrossbow,
        HeroIdleRangerGlaive,
        HeroWalkRangerGlaive,
        HeroStrikeRangerGlaive,
    ] {
        assert!(turning.contains(&id), "{id:?} should turn");
    }
}

/// Every sheet of a hero on their feet, of a dragon friend and of a
/// boss that turns, and no other, is drawn from every side: the 3D view stretches none of their sheets with a breath.
#[test]
fn heroes_and_dragons_are_drawn_from_every_side() {
    for id in SpriteId::ALL {
        // So are the camp's people.
        if sheets::is_folk(id) {
            assert_eq!(crate::facings(id), FACINGS, "{id:?}");
            continue;
        }
        let hero = ["HeroIdle", "HeroWalk", "HeroStrike", "HeroDeed"]
            .iter()
            .any(|sheet| format!("{id:?}").starts_with(sheet));
        let creature = sheets::is_friend(id) || sheets::turns_as_boss(id);
        assert_eq!(crate::facings(id) > 1, hero || creature, "{id:?}");
    }
}

/// Every outfit wears every dye, with every weapon: the shape stays, the cloth
/// changes, and no two dyes look alike, nor like the outfit's own colours.
#[test]
fn every_outfit_wears_every_dye() {
    use crate::{dyed_outfit_sheet, dyes, outfit_cloth};
    let all = [dyes::EMBER, dyes::FROST, dyes::ROYAL, dyes::GILDED, dyes::NIGHT, dyes::JADE, dyes::ROSE];
    for outfit in Outfit::ALL {
        for id in wearers_sheets(outfit) {
            if !format!("{id:?}").starts_with("HeroIdle") {
                continue;
            }
            let mut looks = vec![outfit_sheet(id, outfit).unwrap()];
            looks.extend(all.map(|dye| dyed_outfit_sheet(id, outfit, dye).unwrap()));
            for (i, look) in looks.iter().enumerate() {
                for (frame, own) in look.frames.iter().zip(&looks[0].frames) {
                    assert!(
                        frame.chunks(4).zip(own.chunks(4)).all(|(a, b)| a[3] == b[3]),
                        "{outfit:?} {id:?}: dye {i} changes the shape"
                    );
                }
                for (j, other) in looks.iter().enumerate().skip(i + 1) {
                    assert!(
                        look.frames.iter().zip(&other.frames).all(|(a, b)| a != b),
                        "{outfit:?} {id:?}: dyes {i} and {j} look alike"
                    );
                }
            }
        }
        // The swatch shown for its own colours is one of its real colours.
        let own = outfit_cloth(outfit);
        assert_ne!(own[0], own[1], "{outfit:?}");
    }
}

/// Each colour a dye changes is really in the outfit's art.
#[test]
fn a_dye_names_only_colours_the_outfit_has() {
    for outfit in Outfit::ALL {
        // As drawn, before the world's finish shades the rim.
        let frames: Vec<Vec<u8>> = wearers_sheets(outfit)
            .into_iter()
            .filter_map(sheets::drawn_by)
            .flat_map(|(draw, _)| draw(Some(outfit)))
            .map(|frame| frame.into_rgba())
            .collect();
        for (color, ..) in sheets::skin_dyes::parts(outfit) {
            assert!(
                frames.iter().any(|frame| frame.chunks(4).any(|pixel| pixel == color)),
                "{outfit:?} has no {color:02x?}"
            );
        }
    }
}

/// A sprite stands about its middle, and the 3D view puts a hero's middle on a
/// corner between pixels: an odd size would put every edge halfway over one,
/// and its rows would flicker as it walks (#75).
#[test]
fn heroes_are_an_even_number_of_pixels_wide_and_tall() {
    for &id in SpriteId::ALL.iter().filter(|&&id| facings(id) > 1) {
        let sheet = sheet(id);
        assert_eq!((sheet.frame_width % 2, sheet.frame_height % 2), (0, 0), "{id:?}");
    }
}

/// Every hero look has its deeds, from every side: no two frames running are
/// alike, so each deed moves, and the fall ends lying down, lower than the
/// hero stands and with their soles' row still under them.
#[test]
fn every_hero_look_dashes_flinches_and_falls() {
    use crate::Deed;
    let looks = SpriteId::ALL.into_iter().filter_map(|id| {
        let name = format!("{id:?}");
        name.strip_prefix("HeroIdle").map(|look| format!("HeroDeed{look}"))
    });
    let rows = |frame: &[u8]| {
        let filled = |y: &usize| frame[y * 24 * 4..][..24 * 4].chunks(4).any(|pixel| pixel[3] > 0);
        ((0..24).find(filled).unwrap(), (0..24).rev().find(filled).unwrap())
    };
    for name in looks {
        let id = SpriteId::ALL.into_iter().find(|id| format!("{id:?}") == name);
        let sheet = sheet(id.unwrap_or_else(|| panic!("no {name}")));
        let per = sheet.frames.len() / FACINGS;
        for facing in 0..FACINGS {
            let frames = &sheet.frames[facing * per..][..per];
            for deed in [Deed::Dash, Deed::Flinch, Deed::Fall] {
                let (first, count) = deed.frames();
                for pair in frames[first..first + count].windows(2) {
                    assert_ne!(pair[0], pair[1], "{name} {facing}: {deed:?} stands still");
                }
            }
            let (first, count) = Deed::Fall.frames();
            assert_eq!(first + count, per, "{name}");
            let ((up, _), (top, bottom)) = (rows(&frames[first]), rows(&frames[per - 1]));
            assert!(top >= up + 3, "{name} {facing}: lies as high as they stood");
            assert_eq!(bottom, 18, "{name} {facing}: lies off the ground");
        }
    }
}
