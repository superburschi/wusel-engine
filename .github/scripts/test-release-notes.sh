#!/usr/bin/env bash
# Tests release-notes.sh in a small repository of its own: which lines the notes have, and in which
# order (.github/release-notes/first.txt).
set -euo pipefail
from=$(cd "$(dirname "$0")/.." && pwd)
w=$(mktemp -d)
trap 'rm -rf "$w"' EXIT
mkdir -p "$w/.github/scripts" "$w/.github/release-notes"
cp "$from"/scripts/{release-notes,version}.sh "$w/.github/scripts/"
cd "$w"
# (nothing of the settings of whoever runs this)
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Anna GIT_AUTHOR_EMAIL=anna@example.org GIT_COMMITTER_NAME=Anna GIT_COMMITTER_EMAIL=anna@example.org
unset GITHUB_ACTIONS
git init -q
printf '[workspace.package]\nversion = "0.7.0"\n' > Cargo.toml
git add Cargo.toml
commit() { printf 'What\n\n%s\n' "$1" | git commit -q --allow-empty -F -; }
order=.github/release-notes/first.txt
notes() { .github/scripts/release-notes.sh "$@"; }
bad=0
is() {
  if [ "$2" = "$3" ]; then echo "ok: $1"; else printf 'FAILED: %s\n--- expected\n%s\n--- is\n%s\n' "$1" "$2" "$3"; bad=1; fi
}

commit 'Changelog: Settlers IV: old'
git tag v0.7.1
commit 'Changelog: The menu is faster'
commit 'Changelog: Settlers IV: towers burn'
commit 'Changelog: Widelands: a line that is
  wrapped'
commit 'Changelog: Settlers I: mines (100% "\n" [a]*)'
commit 'Changelog: A mistake'
commit 'Changelog-drop: A mis'
commit 'Changelog: Settlers IV: ships unload'
asalways='- The menu is faster
- Settlers IV: ships unload
- Settlers IV: towers burn
- Settlers I: mines (100% "\n" [a]*)
- Widelands: a line that is wrapped'
is 'without an order' "$asalways" "$(notes)"
is 'nothing to look at' 'the order of the notes: 0 beginnings, no unknown one' "$(notes --first)"

printf '# the most important\r\n\n- Widelands: a line\r\nSettlers I: mines (100%% "\\n" [a]*)\n  Settlers IV: to  ' > "$order"
is 'in the order of the file' '- Widelands: a line that is wrapped
- Settlers I: mines (100% "\n" [a]*)
- Settlers IV: towers burn
- The menu is faster
- Settlers IV: ships unload' "$(notes)"
is 'all beginnings are known' 'the order of the notes: 3 beginnings, no unknown one' "$(notes --first)"
is 'a test version has the same order' '## Test version

- Widelands: a line that is wrapped' "$(notes --test | sed -n 1,3p)"

# one beginning for two lines, one line for two beginnings: each line once
printf 'Settlers IV:\nSettlers IV: towers\nThe menu\n' > "$order"
is 'each line once' '- Settlers IV: ships unload
- Settlers IV: towers burn
- The menu is faster
- Settlers I: mines (100% "\n" [a]*)
- Widelands: a line that is wrapped' "$(notes)"

# what no line has: no harm to the release, an error of the check
printf 'Settlers IV: old\nA mistake\nthe menu\n' > "$order"
is 'unknown beginnings change nothing' "$asalways" "$(notes)"
is 'the check names them' 'in an older release: Settlers IV: old
no line of the notes begins with: A mistake
no line of the notes begins with: the menu
exit 1' "$(notes --first || echo "exit $?")"

# after the release the file may stay
printf 'Settlers IV: towers\n' > "$order"
git tag v0.7.8
is 'after the release' 'in an older release: Settlers IV: towers
the order of the notes: 1 beginnings, no unknown one' "$(notes --first)"
is 'a release without lines' 'Small fixes and improvements inside the engine, nothing new to see this time.' "$(notes)"
exit "$bad"
