# emberbound_audio

Plays the sounds and music that `crates/sound` synthesises. Presentation (needs the audio backend).

- `attacks.rs`: which sounds each weapon's blows and hits make.
- `cues.rs`: when each sound plays (from gameplay messages such as `GameCue`).
- `music.rs`: each screen's and realm's track, crossfades, the combat layer.
- `lib.rs`: `SoundPlugin`, volumes from the profile's settings.
