# emberbound_view3d

The 3D view, on in every run and in the Hearth camp (`WORLD_SCREENS`): every world sprite drawn as a voxel twin, the ground and water in
3D, one sun per realm and a finish pass. Presentation only: it never touches gameplay entities;
twinned sprites are only taken out of the 2D camera's list. Needs the renderer.

- `twins.rs` (voxel twins of sprites), `voxel.rs` (pixel art to voxel meshes), `terrain.rs` (3D ground, water, trees, rocks), `light.rs` (each realm's sun and grade) with the day that wears on over a run (`Mood::at`, `wear_on`, #619), `through.rs` (the hero seen through what covers them), `lamps.rs` (lights in dark realms, the camp's fire and torches), `sky.rs` (the stars past the camp's cliff), `finish.rs` (finish pass), `life.rs` (gait, breathing), `steps.rs`, `ambience.rs`, `storm.rs` (the weather's rain, snow, sand, mist and embers).
- Look direction: `docs/art.md`.
