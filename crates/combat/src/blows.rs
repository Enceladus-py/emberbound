//! Run variety: what the newer kut hang on the hero's own blows.
//!
//! [`crate::damage::resolve`] writes a [`BlowLanded`] for every blow of the
//! hero's own (`AttackProfile::hero_blow`) that lands on a monster or a
//! dragon; the kut that answer it (Erlik's Thirst, Mercy Stroke, Stormcall,
//! Rimebite, Smoulder) read it later in the same step's `Resolve`. A blow
//! one of them deals in turn (an execution, an arc) waits in [`FollowUps`]
//! and is struck at the start of the next step's `Combat`, so a pause or a
//! boon pick in between cannot drop it.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageRequest};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::progression::HeroStats;
use emberbound_domain::wishes::Bargain;

use crate::duet::BreathLanded;
use crate::ward::Ward;

/// One of the hero's own blows landed. Only `combat` reads it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct BlowLanded {
    pub target: Entity,
    pub victim: ActorKind,
    pub amount: f32,
    pub critical: bool,
    pub position: Vec2,
    pub fatal: bool,
}

/// Blows the kut owe, struck at the start of the next step: each from a
/// point, or (`None`) from where its target stands when it is struck.
#[derive(Resource, Default, Debug)]
pub struct FollowUps(Vec<(Entity, AttackProfile, Option<Vec2>)>);

impl FollowUps {
    /// Owes `target` a blow of `attack` from `origin`, once: a second blow
    /// owed to the same target in the same step is dropped.
    pub fn owe(&mut self, target: Entity, attack: AttackProfile, origin: Vec2) {
        self.push(target, attack, Some(origin));
    }

    /// Owes `target` a blow of `attack` struck from where it stands when
    /// the blow falls: from no side, so no shield turns it, however far it
    /// was thrown meanwhile. Once, as [`FollowUps::owe`].
    pub fn owe_point_blank(&mut self, target: Entity, attack: AttackProfile) {
        self.push(target, attack, None);
    }

    fn push(&mut self, target: Entity, attack: AttackProfile, origin: Option<Vec2>) {
        if !self.0.iter().any(|(owed, ..)| *owed == target) {
            self.0.push((target, attack, origin));
        }
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

pub fn reset(mut follow_ups: ResMut<FollowUps>) {
    *follow_ups = FollowUps::default();
}

/// Strikes every blow owed since the last step. Bodies move in `Movement`,
/// before this (`Combat`) and `damage::resolve`, so a point-blank blow
/// lands from where its target stands. One whose target is gone is
/// dropped.
pub fn release(
    mut follow_ups: ResMut<FollowUps>,
    targets: Query<&Transform>,
    mut damage: MessageWriter<DamageRequest>,
) {
    for (target, attack, origin) in follow_ups.0.drain(..) {
        let origin = origin.or_else(|| targets.get(target).ok().map(|at| at.translation.truncate()));
        if let Some(origin) = origin {
            damage.write(DamageRequest { target, attack, origin });
        }
    }
}

/// What `damage::resolve` needs of the newer kut: the ember ward, and where
/// to tell of the hero's blows. One parameter, so `resolve` keeps room.
#[derive(SystemParam)]
pub struct Kut<'w> {
    run: Res<'w, emberbound_core::RunStats>,
    ward: ResMut<'w, Ward>,
    landed: MessageWriter<'w, BlowLanded>,
    breaths: MessageWriter<'w, BreathLanded>,
}

impl Kut<'_> {
    /// The wishing tree's bargain in force (#615).
    pub fn bargain(&self) -> Bargain {
        self.run.wishes.now()
    }

    /// Whether the ember ward turns this blow on the hero aside (and so
    /// starts rekindling).
    pub fn ward_blocks(&mut self, stats: &HeroStats) -> bool {
        self.ward.block(stats)
    }

    /// Tells the kut of a blow of the hero's that landed.
    pub fn landed(&mut self, blow: BlowLanded) {
        self.landed.write(blow);
    }

    /// Tells the duet of a foe the dragon's breath hurt (#557).
    pub fn breathed_on(&mut self, target: Entity) {
        self.breaths.write(BreathLanded { target });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owed_blows_are_struck_once_in_the_next_step() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageRequest>()
            .init_resource::<FollowUps>()
            .add_systems(Update, release);
        let (a, b) = (app.world_mut().spawn_empty().id(), app.world_mut().spawn_empty().id());
        let blow = AttackProfile::flat(5.0, 0.0);
        {
            let mut owed = app.world_mut().resource_mut::<FollowUps>();
            owed.owe(a, blow, Vec2::ZERO);
            owed.owe(a, AttackProfile::flat(50.0, 0.0), Vec2::ZERO);
            owed.owe(b, blow, Vec2::X);
        }
        app.update();
        let struck: Vec<DamageRequest> =
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
        assert_eq!(struck.len(), 2);
        assert_eq!((struck[0].target, struck[0].attack.damage), (a, 5.0));
        assert_eq!(struck[1].target, b);
        assert!(app.world().resource::<FollowUps>().is_empty());
        app.update();
        assert!(app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().next().is_none());
    }

    /// A point-blank blow is struck from where its target stands when it
    /// falls, not where it stood when it was owed.
    #[test]
    fn a_point_blank_blow_comes_from_where_its_target_stands() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageRequest>()
            .init_resource::<FollowUps>()
            .add_systems(Update, release);
        let thrown = app.world_mut().spawn(Transform::from_xyz(40.0, -12.0, 0.0)).id();
        let gone = app.world_mut().spawn_empty().id();
        {
            let mut owed = app.world_mut().resource_mut::<FollowUps>();
            owed.owe_point_blank(thrown, AttackProfile::flat(99.0, 0.0));
            owed.owe_point_blank(gone, AttackProfile::flat(99.0, 0.0));
        }
        app.update();
        let struck: Vec<DamageRequest> =
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
        assert_eq!(struck.len(), 1, "a target with nowhere to stand is not struck");
        assert_eq!((struck[0].target, struck[0].origin), (thrown, Vec2::new(40.0, -12.0)));
    }
}
