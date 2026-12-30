#!/usr/bin/env bash
# Puts the files on the `android-latest` pre-release, in place of the last ones (android.yml).
#
#   scripts/publish-apks.sh TITLE NOTES.md FILE...
#
# The old files stay until the new ones are up: those go up as `new-NAME` and only then change
# places. Safe to run again after a failure, wherever that stopped.
set -euo pipefail
title="$1" notes="$2"
shift 2
tag=android-latest

if ! gh release view "$tag" > /dev/null; then
    # No --target: GitHub refuses the workflow's token a tag on a commit whose workflow files
    # main has changed since. The notes name the commit.
    gh release create "$tag" "$@" --prerelease --latest=false --title "$title" --notes-file "$notes"
    exit
fi

# The API address of the release's file with this name, or nothing.
asset() {
    gh release view "$tag" --json assets --jq ".assets[] | select(.name == \"$1\") | .apiUrl"
}
rename() {
    gh api --silent --method PATCH "$1" -f name="$2"
}

staged="$(mktemp -d)"
trap 'rm -rf "$staged"' EXIT
for file in "$@"; do
    cp "$file" "$staged/new-$(basename "$file")"
done
gh release upload "$tag" "$staged"/new-* --clobber

for file in "$@"; do
    name="$(basename "$file")"
    new="$(asset "new-$name")"
    current="$(asset "$name")"
    old="$(asset "old-$name")"
    if [ -n "$current" ]; then
        # Left by a run that failed after its swap.
        if [ -n "$old" ]; then gh api --silent --method DELETE "$old"; fi
        rename "$current" "old-$name"
        old="$current"
    fi
    rename "$new" "$name"
    if [ -n "$old" ]; then gh api --silent --method DELETE "$old"; fi
done
# Last: the title and the notes say which build is out.
gh release edit "$tag" --draft=false --prerelease --title "$title" --notes-file "$notes"
