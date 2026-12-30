# emberbound_audio

Plays the sounds and music that `crates/sound` synthesises. Presentation (needs the audio backend).

- `attacks.rs`: which sounds each weapon's blows and hits make, how high, and how steady blows step back (`Pace`, `Hits`).
- `cues.rs`: when each sound plays (from gameplay messages such as `GameCue`).
- `music.rs`: each screen's and realm's track, played live (`Playing`, a Bevy audio source), crossfades, the combat layer.
- `lib.rs`: `SoundPlugin`, volumes from the profile's settings, no take twice running (`LastTakes`), a crowd of blows played softer (`crowded`).
