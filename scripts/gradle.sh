#!/usr/bin/env bash
# Runs the Android app's Gradle with the given arguments, and again after a
# pause when a download was refused or broke off: Maven answers 429 (too many
# requests) at times. Any other failure ends it at once.
#
#   scripts/gradle.sh assembleRelease -Pbuild=12
#
# GRADLE_PAUSE: seconds before the second try (60); each next pause is twice
# as long. GRADLE: the command, for trying this script out.
set -uo pipefail
cd "$(dirname "$0")/../mobile/android"
log=$(mktemp)
trap 'rm -f "$log"' EXIT
pause=${GRADLE_PAUSE:-60}
for try in 1 2 3 4; do
  "${GRADLE:-./gradlew}" --no-daemon --console=plain "$@" 2>&1 | tee "$log"
  status=${PIPESTATUS[0]}
  [ "$status" = 0 ] && exit 0
  if [ "$try" = 4 ] || ! grep -qE 'Could not (GET|HEAD) |Could not download |Downloading .* failed' "$log"; then
    exit "$status"
  fi
  echo "A download failed; trying again in $pause s."
  sleep "$pause"
  pause=$((pause * 2))
done
