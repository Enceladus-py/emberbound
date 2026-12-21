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
/// round its shape, and no dye ever changes it.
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

/// A sheet drawn from every side holds the same run of frames for each
/// of the eight facings: every hero's is idle 4 (each breath held two
/// frames), walk 4 and strike 3.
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
        let expected = if name.starts_with("HeroStrike") { 3 } else { 4 };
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
