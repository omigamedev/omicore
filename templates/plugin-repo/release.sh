#!/usr/bin/env bash
# An Omi plugin's release, made from its own repository on a machine with SolidCraft and the
# GitHub CLI: copy omicore's templates/plugin-repo/release.sh into the plugin's repository.
#
#   ./release.sh [--dry-run]
#
# It reads the id, name and version from solidcraft-workshop.json, then:
#   1. checks the tree is clean and on main (a dry run takes any branch, such as a release
#      branch before it is merged), and that release-notes/<version>.md is there;
#   2. builds <id>-<version>.zip from the omicore pinned in core/ and runs its host tests in
#      SolidCraft (core/build.sh --test; SOLIDCRAFT_CLI or solidcraft-cli on the PATH);
#   3. checks the listing and the pictures against the crate (core/tools/check_publish.py);
#   4. tags v<version> (unless the tag is already there, on this commit), pushes main and the tag,
#      and makes the GitHub release "<name> <version>" with the release notes and the zip, or
#      attaches the zip to the release when one is already there. A zip already attached is never
#      replaced.
# With --dry-run it stops after step 3: nothing is tagged, pushed or published.
#
# Then refresh the listing on the SolidCraft Workshop from GitHub: it reads solidcraft-workshop.json
# from main, the pictures at the tag and the package from the release.
set -euo pipefail
cd "$(dirname "$0")"

DRY=""
case "${1:-}" in
    --dry-run) DRY=1 ;;
    "") ;;
    *) echo "usage: ./release.sh [--dry-run]" >&2; exit 2 ;;
esac

PY=""
for candidate in python3 python py; do
    if command -v "$candidate" >/dev/null 2>&1 && "$candidate" -c "import sys; sys.exit(sys.version_info < (3, 8))" >/dev/null 2>&1; then
        PY="$candidate"
        break
    fi
done
[ -n "$PY" ] || { echo "release.sh needs Python 3.8 or later" >&2; exit 1; }
command -v gh >/dev/null 2>&1 || { echo "release.sh needs the GitHub CLI (gh), signed in" >&2; exit 1; }

field() { "$PY" -c "import json, sys; print(json.load(open('solidcraft-workshop.json', encoding='utf-8'))[sys.argv[1]])" "$1"; }
ID=$(field id)
NAME=$(field name)
VERSION=$(field version)
TAG="v$VERSION"
ZIP="$ID-$VERSION.zip"
echo "releasing $NAME $VERSION ($ID) as $TAG"

# 1. A clean main, with its release notes.
[ -z "$(git status --porcelain)" ] || { echo "the working tree has changes: commit or stash them first" >&2; exit 1; }
[ -n "$DRY" ] || [ "$(git rev-parse --abbrev-ref HEAD)" = main ] || { echo "release from main (./release.sh --dry-run checks any branch)" >&2; exit 1; }
[ -f "release-notes/$VERSION.md" ] || { echo "release-notes/$VERSION.md is missing" >&2; exit 1; }
if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
    [ "$(git rev-list -n 1 "$TAG")" = "$(git rev-parse HEAD)" ] || { echo "$TAG is already on another commit" >&2; exit 1; }
fi

# 2. The zip, from core/, with the host tests.
core/build.sh --plugin "$ID" --out "$PWD" --test
[ -f "$ZIP" ] || { echo "core/ builds $(ls "$ID"-*.zip 2>/dev/null), not $ZIP: move core/ to the omicore commit that has $ID $VERSION" >&2; exit 1; }

# 3. The listing and its pictures.
"$PY" core/tools/check_publish.py --listing .

if [ -n "$DRY" ]; then
    echo "dry run: $ZIP is built and checked; nothing was tagged, pushed or published"
    exit 0
fi

# 4. Tag, push and publish.
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || git tag "$TAG"
git push origin main "$TAG"
if gh release view "$TAG" >/dev/null 2>&1; then
    if gh release view "$TAG" --json assets --jq '.assets[].name' | grep -qx "$ZIP"; then
        echo "$TAG already has $ZIP: left as it is"
    else
        gh release upload "$TAG" "$ZIP"
    fi
else
    gh release create "$TAG" "$ZIP" --verify-tag --title "$NAME $VERSION" --notes-file "release-notes/$VERSION.md"
fi
gh release view "$TAG" --json url,assets --jq '.url, (.assets[] | "  \(.name), \(.size) bytes")'
echo "now refresh the listing on the SolidCraft Workshop from GitHub"
