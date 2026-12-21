# emberbound_sound

Every sound effect and the music, synthesised in code (no deps, engine-free). Check: `scripts/check.sh sound`.

- `catalogue.rs`: each sound as a short synth recipe. `synth.rs`: oscillators, envelope, slide, vibrato, filter.
- `music.rs`: the tracker (`Song`: four channels of note strings, rendered to seamless loops). `songs.rs`: the game's songs.
- Playing them in the game is `crates/audio`.
