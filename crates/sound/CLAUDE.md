# emberbound_sound

Every sound effect and the music, synthesised in code (no deps, engine-free). Check: `scripts/check.sh sound`.

- `catalogue.rs`: each sound as a short synth recipe. `synth.rs`: oscillators, envelope, slide, vibrato, filter.
  A sound heard often has several takes, each written differently (`SoundId::takes`); `the_takes_of_a_blow_are_different_sounds` measures it.
- `music.rs`: the tracker's notation (`Song`: `Section`s of note strings, and the `forms` they are played in; parsed into a `Score`). `player.rs`: a `Performance` plays a score live, sample by sample, so songs are minutes long and cost no start-up time or memory. `songs.rs` and `songs/`: the game's songs, a file each.
- `night.rs`: when the camp's fire pops and its night sounds play. `examples/camp.rs` renders minutes of the camp to a WAV to listen to, `examples/attacks.rs` each weapon's blows, `examples/songs.rs` every song, with its length, loudness and cost (without a folder it only measures).
- Playing them in the game is `crates/audio`.
