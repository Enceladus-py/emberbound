# Patched dependencies

## `wgpu-hal`

`wgpu-hal` 30.0.2 from crates.io with one file replaced: `src/vulkan/descriptor.rs`, as merged upstream in
[gfx-rs/wgpu#10264](https://github.com/gfx-rs/wgpu/pull/10264) (commit `573944a971`).

Without it the Android app aborts as the first 3D scene loads: phones' Vulkan drivers (seen on a Mali-G76) may refuse
a descriptor set from a pool that still has room, and 30.0.2 takes that for impossible
([gfx-rs/wgpu#10263](https://github.com/gfx-rs/wgpu/issues/10263)).

Remove this folder, and `[patch.crates-io]` and `exclude` in the root `Cargo.toml`, once Bevy uses a `wgpu` with the
fix: 31, or a 30.x with the backport ([gfx-rs/wgpu#11397](https://github.com/gfx-rs/wgpu/pull/11397)).

## `bevy_render`

`bevy_render` 0.20.1 from crates.io with two changes, for phones and tablets alone.

**`src/renderer/render_context.rs`**: a frame's command encoders are finished one after another instead of in parallel.
Finished in parallel, Mali GPUs now and then draw a frame with blocks of another image in it
([bevyengine/bevy#26836](https://github.com/bevyengine/bevy/issues/26836), seen there on a Mali-G720 and a Mali-G78, and
by us on a Mali-G76, where the GPU also stops after a minute or so of play). Both reports there say this change cures the
wrong frames.

**`src/batching/gpu_preprocessing.rs`**: the CPU prepares what is drawn, on every phone. Bevy already does so for Adreno
730 and older and for old Mali drivers. On the Adreno 830 the GPU doing it hangs, and can take the whole phone with it
([bevyengine/bevy#26691](https://github.com/bevyengine/bevy/issues/26691); a Galaxy S25 froze on our build too, and
runs it with this change). iOS does the same since an iPad with an M4 restarted its GPU during the opening story, with
this and GPU light clustering on (#75); which of the two did it is not known, so `View3dPlugin` turns the other off there.

Remove it, and its line in `[patch.crates-io]`, once Bevy has fixes of its own for both.
