#!/usr/bin/env bash
# Writes what Google Play and the App Store ask about the game's achievements
# (docs/mobile.md) into target/store:
#
#   play-achievements.zip      for the Play Console's import, pictures included
#   play-achievements-2.zip    the same, should the first bring no pictures: Google's two help pages
#                              spell the name of the file that assigns them in two ways
#   achievements/game-center/  a table to copy into App Store Connect, and the pictures
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/store
rm -rf target/store/achievements target/store/play-achievements.zip target/store/play-achievements-2.zip
cargo run -q -p emberbound_domain --example achievements -- "$out/achievements"
# No folders inside: Google refuses them.
python3 - "$out" <<'END'
import pathlib, sys, zipfile
out = pathlib.Path(sys.argv[1])
for pack, icons in [("play-achievements", "AchievementsIconsMappings.csv"),
                    ("play-achievements-2", "AchievementsIconMappings.csv")]:
    with zipfile.ZipFile(out / f"{pack}.zip", "w", zipfile.ZIP_DEFLATED) as pack:
        for file in sorted((out / "achievements/play").iterdir()):
            pack.write(file, icons if file.name == "AchievementsIconsMappings.csv" else file.name)
END
ls "$out"/play-achievements*.zip
