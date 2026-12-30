//! The light of each realm: one low, warm sun with long shadows and a
//! weak, cool sky.
//!
//! The light is the look, and Emberbound's is late and golden: the sun
//! sits low, so every tree, rock and hero throws a long shadow, and the
//! sky is weak and cool, so the shade is deep and blue and the lit faces
//! glow warm against it. That split of warm light and cool shade is what
//! gives the world depth and its own mood. There is one sun, one shadow
//! cascade with a small map filtered just enough to soften its steps, and
//! an even sky light, and nothing else to pay for on a phone.

use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;
use emberbound_core::ground::GroundLook;
use emberbound_core::{GameState, HeroState, PlayerProfile, RunStats, Tuning};
use emberbound_domain::flight::Sky;
use emberbound_domain::profile::RealmId;

use crate::finish::Finish;
use crate::lamps::Lantern;
use crate::twins::BodyLight;
use crate::{CAMERA_FAR, StageCamera};

/// Shadow map size: small enough for phones, sharp enough at a texel per
/// world unit.
const SHADOW_MAP: usize = 1024;
/// The shadow map on Low graphics quality: softer, blockier shadows for a
/// quarter of the work.
const SHADOW_MAP_LOW: usize = 512;

/// The light of a realm.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mood {
    /// Sunlight, in lux, and its colour.
    pub sun: f32,
    pub sun_color: Color,
    /// Where the sunlight goes: from low on the upper left, behind the
    /// camera, so faces turned to the player are lit and shadows fall long,
    /// to the right and away.
    pub travel: Vec3,
    /// Sky light, and its colour: what lights the shade.
    pub sky: f32,
    pub sky_color: Color,
    /// What shows where nothing is drawn yet.
    pub void: Color,
    /// The finish pass's grade (see [`crate::finish`]): saturation,
    /// contrast, vignette strength, how much the darks and mids are
    /// lifted, a tint added to the darks and one added to the lights.
    pub saturation: f32,
    pub contrast: f32,
    pub vignette: f32,
    pub lift: f32,
    pub shade: Vec4,
    pub glow: Vec4,
    /// The realm's own colours, from its shade to its light: the finish
    /// pass leans every muted colour towards them, keeping its brightness,
    /// so the whole realm shares one palette.
    pub ramp: [Color; 4],
    /// How brightly the realm's molten ground glows of itself, in the
    /// dark as in the sun: its lava and the hot reds and oranges of its
    /// banks and cracks. Nothing glows where this is zero.
    pub lava: f32,
    /// How brightly the hero's own lantern lights them and what is near
    /// them, in lux at the hero (see [`crate::lamps`]). Zero in a realm
    /// with sun enough: the finish pass's warm pool is all it needs there.
    pub lantern: f32,
    /// How brightly each lamp post along the way lights the ground round
    /// it, in lux at its foot. Zero: no lamps.
    pub lamps: f32,
    /// How much more light the bodies on the field take (heroes, monsters,
    /// bosses, dragons, pickups) than the ground they stand on, so they
    /// stand out against a dark ground. One: as lit as the ground.
    pub body: f32,
}

impl Mood {
    /// Yarpak Woods: late afternoon in an old forest. Gold where the sun
    /// gets through, deep blue-green in the shade.
    pub(crate) const WOODS: Self = Self {
        sun: 2_800.0,
        sun_color: Color::srgb(1.0, 0.84, 0.62),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_300.0,
        sky_color: Color::srgb(0.55, 0.7, 0.95),
        void: Color::srgb(0.16, 0.29, 0.18),
        saturation: 1.1,
        contrast: 1.12,
        vignette: 0.1,
        lift: 0.0,
        shade: Vec4::new(-0.01, 0.015, 0.035, 1.0),
        glow: Vec4::new(0.03, 0.015, -0.015, 1.0),
        ramp: [
            Color::srgb_u8(0x1e, 0x2a, 0x2b),
            Color::srgb_u8(0x2f, 0x4a, 0x3a),
            Color::srgb_u8(0x4f, 0x6b, 0x45),
            Color::srgb_u8(0x9d, 0xa8, 0x6a),
        ],
        lava: 0.0,
        lantern: 0.0,
        lamps: 0.0,
        body: 1.0,
    };

    /// Buzkar: a pale winter sun low over the snow, the shade a deep cold
    /// blue.
    pub(crate) const SNOW: Self = Self {
        sun: 2_500.0,
        sun_color: Color::srgb(1.0, 0.9, 0.78),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_300.0,
        sky_color: Color::srgb(0.58, 0.7, 1.0),
        void: Color::srgb(0.58, 0.64, 0.75),
        saturation: 1.04,
        contrast: 1.1,
        vignette: 0.1,
        lift: 0.0,
        shade: Vec4::new(-0.01, 0.01, 0.04, 1.0),
        glow: Vec4::new(0.025, 0.012, -0.01, 1.0),
        ramp: [
            Color::srgb_u8(0x1d, 0x24, 0x33),
            Color::srgb_u8(0x3e, 0x4c, 0x66),
            Color::srgb_u8(0x8a, 0x9b, 0xb0),
            Color::srgb_u8(0xdc, 0xe3, 0xe8),
        ],
        lava: 0.0,
        lantern: 0.0,
        lamps: 0.0,
        body: 1.0,
    };

    /// Kumsar: the desert at dusk, the sand burning orange in the last sun
    /// and violet in the shade.
    pub(crate) const DUNES: Self = Self {
        sun: 2_800.0,
        sun_color: Color::srgb(1.0, 0.78, 0.55),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_200.0,
        sky_color: Color::srgb(0.72, 0.6, 0.9),
        void: Color::srgb(0.6, 0.45, 0.3),
        saturation: 1.08,
        contrast: 1.12,
        vignette: 0.1,
        lift: 0.0,
        shade: Vec4::new(0.02, -0.005, 0.035, 1.0),
        glow: Vec4::new(0.035, 0.012, -0.02, 1.0),
        ramp: [
            Color::srgb_u8(0x2a, 0x1f, 0x24),
            Color::srgb_u8(0x6b, 0x4a, 0x3a),
            Color::srgb_u8(0xb0, 0x85, 0x5a),
            Color::srgb_u8(0xe3, 0xc2, 0x8f),
        ],
        lava: 0.0,
        lantern: 0.0,
        lamps: 0.0,
        body: 1.0,
    };

    /// Sazkara: blue hour over the bog. The sun is low and orange and the
    /// shade a violet fog, but the bog is dark of itself (black water, wet
    /// mud), so the sky is strong, the darks are lifted, the hero carries a
    /// lantern and lamps stand along the way: the mood stays, and the hero
    /// and every creature stay easy to see (#283).
    pub(crate) const MARSH: Self = Self {
        sun: 2_700.0,
        sun_color: Color::srgb(1.0, 0.78, 0.58),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_900.0,
        sky_color: Color::srgb(0.62, 0.66, 0.88),
        void: Color::srgb(0.16, 0.2, 0.2),
        saturation: 1.0,
        contrast: 1.04,
        vignette: 0.1,
        lift: 0.2,
        shade: Vec4::new(0.01, 0.0, 0.03, 1.0),
        glow: Vec4::new(0.03, 0.012, -0.01, 1.0),
        ramp: [
            Color::srgb_u8(0x26, 0x2a, 0x36),
            Color::srgb_u8(0x3d, 0x52, 0x46),
            Color::srgb_u8(0x6f, 0x82, 0x73),
            Color::srgb_u8(0xc8, 0xd2, 0xc4),
        ],
        lava: 0.0,
        lantern: 1_400.0,
        lamps: 900.0,
        body: 1.3,
    };

    /// Kulzar: a pale sun through a sky heavy with ash, the rock and the
    /// shade cool slate, and only the lava glowing orange from below. The
    /// realm used to lean everything red, sun and shade and palette, until
    /// the red imps and slimes vanished into it (#337): now the fire is
    /// the lava's alone, so creatures, lava and ground each read at a
    /// glance. Basalt is dark, so, as in Sazkara, the sky is strong, the
    /// darks are lifted, the hero carries a lantern and braziers burn along
    /// the way (#283).
    pub(crate) const CALDERA: Self = Self {
        sun: 2_500.0,
        sun_color: Color::srgb(1.0, 0.86, 0.74),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_900.0,
        sky_color: Color::srgb(0.6, 0.62, 0.74),
        void: Color::srgb(0.13, 0.12, 0.15),
        saturation: 1.0,
        contrast: 1.06,
        vignette: 0.1,
        lift: 0.22,
        shade: Vec4::new(0.0, 0.005, 0.03, 1.0),
        glow: Vec4::new(0.02, 0.012, 0.0, 1.0),
        ramp: [
            Color::srgb_u8(0x1f, 0x1e, 0x27),
            Color::srgb_u8(0x36, 0x35, 0x42),
            Color::srgb_u8(0x62, 0x60, 0x6e),
            Color::srgb_u8(0xb4, 0xb0, 0xb8),
        ],
        lava: 0.5,
        lantern: 1_300.0,
        lamps: 850.0,
        body: 1.35,
    };

    /// The Hearth camp (#424): a clear night in the woods, bright enough to
    /// know every face by. The moon is a low, pale sun, the sky deep blue,
    /// and the camp's fire ([`crate::lamps::light_fire`]) the one warm light.
    pub(crate) const CAMP: Self = Self {
        sun: 1_900.0,
        sun_color: Color::srgb(0.84, 0.86, 1.0),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_250.0,
        sky_color: Color::srgb(0.58, 0.62, 0.9),
        void: Color::srgb(0.05, 0.08, 0.1),
        saturation: 1.08,
        contrast: 1.06,
        vignette: 0.22,
        lift: 0.12,
        shade: Vec4::new(-0.005, 0.0, 0.03, 1.0),
        glow: Vec4::new(0.03, 0.012, -0.015, 1.0),
        ramp: [
            Color::srgb_u8(0x17, 0x1c, 0x2e),
            Color::srgb_u8(0x2c, 0x3a, 0x44),
            Color::srgb_u8(0x5a, 0x5c, 0x4c),
            Color::srgb_u8(0xd8, 0xa8, 0x70),
        ],
        lava: 0.0,
        lantern: 0.0,
        lamps: 0.0,
        body: 1.7,
    };

    /// The undercity (#549): dim blue light from nowhere, black all round, the
    /// torches by each gate and the hero's lantern the warmth in it. Bright
    /// enough to tell every statue by.
    pub(crate) const HALLS: Self = Self {
        sun: 1_500.0,
        sun_color: Color::srgb(0.78, 0.8, 1.0),
        travel: Vec3::new(0.45, -1.0, -0.6),
        sky: 1_150.0,
        sky_color: Color::srgb(0.6, 0.6, 0.86),
        void: Color::srgb(0.018, 0.016, 0.028),
        saturation: 1.05,
        contrast: 1.06,
        vignette: 0.3,
        lift: 0.08,
        shade: Vec4::new(0.0, 0.0, 0.025, 1.0),
        glow: Vec4::new(0.025, 0.01, -0.01, 1.0),
        lantern: 900.0,
        body: 1.5,
        ..Self::CAMP
    };

    /// This light with the day `hour` on (#619): 0.0 as the realm has it,
    /// [`SUNSET`] and [`NIGHT`]. The sun keeps its place, so the shadows baked
    /// into the ground stay true; it turns red and then a pale moon. The night
    /// is one to see by: the bodies on the field take more light, the darks
    /// are lifted and the hero lights a lantern. A realm dark of itself, where
    /// that burns all day, changes only a little.
    pub(crate) fn at(self, hour: f32) -> Self {
        let much = if self.lantern > 0.0 { DARK_REALM } else { 1.0 };
        let sunset = Self {
            sun: self.sun * (1.0 - 0.05 * much),
            sun_color: self.sun_color.mix(&Color::srgb(1.0, 0.58, 0.38), 0.48 * much),
            sky_color: self.sky_color.mix(&Color::srgb(0.74, 0.54, 0.86), 0.35 * much),
            glow: self.glow + Vec4::new(0.015, 0.0, -0.005, 0.0) * much,
            body: self.body.max(1.1),
            ..self
        };
        let night = Self {
            sun: self.sun * (1.0 - 0.22 * much),
            sun_color: self.sun_color.mix(&Color::srgb(0.68, 0.78, 1.0), 0.85 * much),
            sky_color: self.sky_color.mix(&Color::srgb(0.46, 0.55, 0.96), 0.6 * much),
            void: self.void.mix(&Color::srgb(0.05, 0.07, 0.12), 0.6 * much),
            lift: self.lift.max(0.12),
            shade: self.shade + Vec4::new(-0.005, 0.0, 0.015, 0.0) * much,
            body: self.body.max(1.3),
            lantern: self.lantern.max(1_100.0),
            ..self
        };
        if hour <= SUNSET {
            self.mix(&sunset, hour.max(0.0) / SUNSET)
        } else {
            sunset.mix(&night, ((hour - SUNSET) / (NIGHT - SUNSET)).min(1.0))
        }
    }

    /// What changes with the hour, `share` of the way to `to`.
    fn mix(self, to: &Self, share: f32) -> Self {
        let ease = |a: f32, b: f32| a + (b - a) * share;
        Self {
            sun: ease(self.sun, to.sun),
            sun_color: self.sun_color.mix(&to.sun_color, share),
            sky_color: self.sky_color.mix(&to.sky_color, share),
            void: self.void.mix(&to.void, share),
            lift: ease(self.lift, to.lift),
            shade: self.shade.lerp(to.shade, share),
            glow: self.glow.lerp(to.glow, share),
            body: ease(self.body, to.body),
            lantern: ease(self.lantern, to.lantern),
            ..self
        }
    }

    /// The light on `screen`: the camp's, the undercity's, that of the area the
    /// dragon flies over in the ember vale, or in a run its realm's.
    pub(crate) fn on(screen: GameState, hero: &HeroState, tuning: &Tuning) -> Self {
        match screen {
            GameState::Hearth => Self::CAMP,
            GameState::Undercity => Self::HALLS,
            GameState::EmberVale => {
                let area = tuning.bond.flight.area(hero.dragon);
                Self::of(area.realm).over(&area.sky)
            }
            _ => Self::of(hero.realm),
        }
    }

    /// This realm's light under the `sky` of a dragon's area. No lamps there:
    /// their posts would stand before the embers.
    fn over(self, sky: &Sky) -> Self {
        let color = |(red, green, blue): (f32, f32, f32)| Color::srgb(red, green, blue);
        let mood = self.at(sky.hour);
        // A dragon stands out over ground of its own colours.
        let body = mood.body.max(FLYER_BODY);
        Self { sun_color: color(sky.sun), sky_color: color(sky.shade), lamps: 0.0, body, ..mood }
    }

    /// The light of `realm`.
    pub(crate) fn of(realm: RealmId) -> Self {
        match GroundLook::of(realm) {
            look if look == GroundLook::SNOW => Self::SNOW,
            look if look == GroundLook::DUNES => Self::DUNES,
            look if look == GroundLook::MARSH => Self::MARSH,
            look if look == GroundLook::CALDERA => Self::CALDERA,
            _ => Self::WOODS,
        }
    }
}

/// How much more light than the ground the dragon takes over its area, at least.
const FLYER_BODY: f32 = 1.5;
/// How much of the day's change a realm dark of itself sees.
const DARK_REALM: f32 = 0.3;
/// The hours of a run's day: the sun going down, and the night.
const SUNSET: f32 = 1.0;
const NIGHT: f32 = 2.0;
/// When the light starts to turn, in seconds of the run, when the sun goes
/// down and when it is night. A run goes on for some twenty minutes.
const TURNS: f32 = 240.0;
const GOES_DOWN: f32 = 600.0;
const DARK: f32 = 900.0;
/// The most the hour moves in a second: the dawn of a cleared realm takes a
/// few breaths.
const HURRY: f32 = 0.15;
/// The light is set anew for a change of the hour this large, not each frame.
const STEP: f32 = 0.01;
/// The bodies' light goes in steps this large: each is a set of materials.
const BODY_STEP: f32 = 0.1;

/// The hour of this run's day, and the one the light was last set for.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Day {
    hour: f32,
    lit: f32,
}

/// The hour a run is to have `elapsed` seconds in. Dawn breaks over a realm
/// once it is cleared.
fn hour(elapsed: f32, cleared: bool) -> f32 {
    if cleared {
        return 0.0;
    }
    if elapsed <= GOES_DOWN {
        SUNSET * ((elapsed - TURNS) / (GOES_DOWN - TURNS)).max(0.0)
    } else {
        SUNSET + (NIGHT - SUNSET) * ((elapsed - GOES_DOWN) / (DARK - GOES_DOWN)).min(1.0)
    }
}

/// Lets the day wear on over a run (#619), from the realm's own light through
/// a red sunset into the night, so twenty minutes don't all look the same.
#[allow(clippy::too_many_arguments)]
pub(crate) fn wear_on(
    time: Res<Time>,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    mut day: ResMut<Day>,
    mut sky: ResMut<GlobalAmbientLight>,
    mut body: ResMut<BodyLight>,
    mut suns: Query<&mut DirectionalLight>,
    mut lanterns: Query<(&mut PointLight, &mut Visibility), With<Lantern>>,
    mut cameras: Query<&mut Camera, With<StageCamera>>,
    mut finishes: ResMut<Assets<Finish>>,
) {
    let (to, most) = (hour(stats.elapsed, stats.cleared), HURRY * time.delta_secs());
    let now = day.hour + (to - day.hour).clamp(-most, most);
    if now != day.hour {
        day.hour = now;
    }
    // The last bit too, so it comes to rest where it should.
    if (now - day.lit).abs() < STEP && (now != to || now == day.lit) {
        return;
    }
    day.lit = now;
    let mood = Mood::of(hero.realm).at(now);
    for mut sun in &mut suns {
        (sun.illuminance, sun.color) = (mood.sun, mood.sun_color);
    }
    (sky.brightness, sky.color) = (mood.sky, mood.sky_color);
    body.0 = (mood.body / BODY_STEP).round() * BODY_STEP;
    for (mut light, mut visibility) in &mut lanterns {
        light.intensity = crate::lamps::lantern_light(&mood);
        visibility.set_if_neq(lantern_shows(&mood));
    }
    for mut camera in &mut cameras {
        camera.clear_color = ClearColorConfig::Custom(mood.void);
    }
    for (_, finish) in finishes.iter_mut() {
        *finish = Finish::new(finish.stage.clone(), mood);
    }
}

/// A lantern that gives no light costs none.
pub(crate) fn lantern_shows(mood: &Mood) -> Visibility {
    if mood.lantern > 0.0 { Visibility::Inherited } else { Visibility::Hidden }
}

/// Lights the run's realm.
pub(crate) fn set_up(
    mut commands: Commands,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
) {
    let mood = Mood::on(*screen.get(), &hero, &tuning);
    commands.spawn((
        DirectionalLight {
            illuminance: mood.sun,
            color: mood.sun_color,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::default().looking_to(mood.travel, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 1.0,
            maximum_distance: CAMERA_FAR,
            first_cascade_far_bound: CAMERA_FAR,
            ..default()
        }
        .build(),
        DespawnOnExit(*screen.get()),
    ));
    commands.insert_resource(GlobalAmbientLight { color: mood.sky_color, brightness: mood.sky, ..default() });
    commands.insert_resource(DirectionalLightShadowMap { size: shadow_map(&profile) });
    commands.insert_resource(BodyLight(mood.body));
    commands.insert_resource(Day::default());
}

/// The shadow map's side for the player's graphics quality.
fn shadow_map(profile: &PlayerProfile) -> usize {
    if profile.settings.graphics.is_low() { SHADOW_MAP_LOW } else { SHADOW_MAP }
}

/// Follows a change of graphics quality made mid-run (from the pause
/// screen's settings).
pub(crate) fn follow_quality(profile: Res<PlayerProfile>, map: Option<ResMut<DirectionalLightShadowMap>>) {
    let Some(mut map) = map else { return };
    let size = shadow_map(&profile);
    if map.size != size {
        map.size = size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberbound_domain::profile::DragonId;

    /// The sun lights the ground and the faces turned to the camera, and
    /// is warm against a cooler sky, which is what makes the shade read.
    #[test]
    fn the_sun_lights_what_the_player_sees() {
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES, Mood::MARSH, Mood::CALDERA] {
            let towards_sun = -mood.travel.normalize();
            assert!(towards_sun.dot(Vec3::Y) > 0.5, "the ground is lit");
            assert!(towards_sun.dot(Vec3::Z) > 0.3, "fronts are lit");
            assert!(towards_sun.dot(Vec3::NEG_X) > 0.2, "from the left");
            let (sun, sky) = (mood.sun_color.to_srgba(), mood.sky_color.to_srgba());
            assert!(sun.red > sun.blue && sky.blue > sky.red, "warm light, cool shade");
            assert!(mood.sun > mood.sky, "the sun leads");
        }
    }

    /// The day of a run (#619): as the realm has it, a red sunset, then a cool
    /// night in which all that matters still shows; dawn once it is cleared.
    #[test]
    fn the_day_wears_on_into_a_night_to_see_by() {
        assert_eq!((hour(0.0, false), hour(TURNS, false)), (0.0, 0.0));
        assert_eq!((hour(GOES_DOWN, false), hour(DARK, false)), (SUNSET, NIGHT));
        assert_eq!((hour(5_000.0, false), hour(5_000.0, true)), (NIGHT, 0.0));
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES, Mood::MARSH, Mood::CALDERA] {
            let (sunset, night) = (mood.at(SUNSET), mood.at(NIGHT));
            assert_eq!((mood.at(0.0).sun, mood.at(0.0).body), (mood.sun, mood.body), "as the realm has it");
            let warmth = |mood: &Mood| mood.sun_color.to_srgba().red - mood.sun_color.to_srgba().blue;
            assert!(warmth(&sunset) > warmth(&mood) && warmth(&night) < warmth(&mood), "red, then the moon");
            if mood.lantern > 0.0 {
                assert!(night.sun > mood.sun * 0.9, "a dark realm gets hardly darker");
            }
            for dark in [sunset, night] {
                assert!(dark.sun > dark.sky && dark.sun >= Mood::CAMP.sun, "lit well enough to play by");
                assert!((1.0..1.6).contains(&dark.body) && dark.body >= mood.body);
                assert_eq!(dark.travel, mood.travel);
            }
            assert!(night.lantern > 0.0 && lantern_shows(&night) == Visibility::Inherited);
        }
        assert_eq!(lantern_shows(&Mood::WOODS), Visibility::Hidden);
    }

    /// Each dragon's area in the ember vale has a light of its own, as good to
    /// see by as a run's night.
    #[test]
    fn every_area_of_the_vale_is_lit_to_see_by() {
        let tuning = Tuning::default();
        let mut seen: Vec<Mood> = Vec::new();
        for &dragon in DragonId::ALL {
            let area = tuning.bond.flight.area(dragon);
            let mood = Mood::of(area.realm).over(&area.sky);
            assert!(mood.sun >= Mood::CAMP.sun && mood.sun > mood.sky, "{dragon:?}");
            assert!(mood.sky >= 1_200.0 && mood.lamps == 0.0, "{dragon:?}");
            assert!(seen.iter().all(|other| other.sun_color != mood.sun_color), "{dragon:?}");
            seen.push(mood);
        }
    }

    /// Kulzar (#195) has a light of its own: only its ground glows, and
    /// the rest of it is cool.
    #[test]
    fn kulzar_glows_under_an_ashen_sky() {
        let caldera = Mood::of(RealmId::Caldera);
        assert_eq!(caldera.sun, Mood::CALDERA.sun);
        assert!(caldera.lava > 0.0);
        for realm in [RealmId::Emberwood, RealmId::Frostfang, RealmId::Sunscar, RealmId::Marsh] {
            assert_eq!(Mood::of(realm).lava, 0.0, "{realm:?}");
        }
        // Only the lava burns: the rock, its shade and the sky are cool
        // slate, so red creatures stand out on it (#337).
        for step in caldera.ramp {
            let step = step.to_srgba();
            assert!(step.blue >= step.red, "a cool palette: {step:?}");
        }
        let sky = caldera.sky_color.to_srgba();
        assert!(sky.blue > sky.red, "a cool sky: {sky:?}");
    }

    /// The bright realms keep their light as it was; the dark ones (#283)
    /// light the hero with a lantern, set lamps along the way and light
    /// the bodies on the field more than the ground, so nothing is lost in
    /// the dark.
    #[test]
    fn the_dark_realms_light_the_hero_and_the_field() {
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES] {
            assert_eq!((mood.lantern, mood.lamps, mood.body), (0.0, 0.0, 1.0));
        }
        for mood in [Mood::MARSH, Mood::CALDERA] {
            assert!(mood.lantern > 0.0 && mood.lamps > 0.0, "a lantern and lamps");
            assert!((1.0..1.6).contains(&mood.body), "bodies stand out, not glow");
            assert!(mood.lift > 0.1, "the darks are lifted");
            assert!(mood.sky > 1_500.0, "a strong sky lights the shade");
            assert!(mood.vignette <= Mood::WOODS.vignette, "no darker edges than the woods");
        }
    }
}
