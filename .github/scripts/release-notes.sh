#!/usr/bin/env bash
# The player-facing notes of a release: the `Changelog:` lines of every
# commit since the last release, wherever they stand in its message (git
# itself takes only those of the last paragraph). A line that was wrapped goes
# on until an empty line or the next `Name:`. A release without any says
# so briefly. A later commit takes a line back, for example one that says the
# same as another, with `Changelog-drop: ` and its text (or how it begins).
# The first release of a new major.minor (0.4, …) has notes
# written by hand, if there are any: .github/release-notes/<major.minor>.md
#   release-notes.sh --test
# is for a version that is made to be tried (version.sh test): what came since the last version of any
# kind. (The next finished release says all of it again: most people had no test versions.)
#   release-notes.sh --missing [language …]
# says instead which of these lines have no translation yet in
# .github/release-notes/words/<language>.json (default: all languages there; history.sh says how
# those files look). They are shown in English then: a hint, never an error.
#   release-notes.sh --first
# looks at the order. The notes begin with what was committed last, unless .github/release-notes/first.txt
# is there: each line of it is a line of the notes or how it begins, the most important one first (empty
# lines and those with a # in front are remarks). What it names comes first and in this order,
# everything else after it as always. A beginning that no line has is left out of a release in
# silence; here it is an error, except if an older release had such a line: the file may stay as it is
# until the next one needs another order.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
if [ "${1:-}" = --missing ]; then
  shift
  words=$here/../release-notes/words
  [ $# -gt 0 ] || set -- $(cd "$words" && ls -- *.json | sed 's/\.json$//')
  lines=$("$0" | sed -E 's/^[ \t]*([-*#]+[ \t]+)?//; s/[ \t\r]+$//' | grep -vE '^(|<!--.*|_.*_)$' || true)
  for l in "$@"; do
    [ -f "$words/$l.json" ] || { echo "no translations into $l"; continue; }
    missing=$(jq -rR --slurpfile w "$words/$l.json" 'select($w[0][.] == null)' <<< "$lines")
    [ -n "$missing" ] || { echo "$l: complete"; continue; }
    n=$(wc -l <<< "$missing")
    # (in a workflow this is shown above its log)
    [ -z "${GITHUB_ACTIONS:-}" ] || echo "::notice title=What is new, in $l::$n lines have no translation yet and will be in English"
    printf '%s: %s missing\n' "$l" "$n"
    sed 's/^/  /' <<< "$missing"
  done
  exit 0
fi
test=; [ "${1:-}" != --test ] || test=1
order=$here/../release-notes/first.txt
first=; [ ! -f "$order" ] || first=$(sed -E 's/[ \t\r]+$//; s/^[ \t]*([-*][ \t]+)?//; /^(#.*)?$/d' "$order")
none=(--exclude 'v*-*')
[ -z "$test" ] || none=()
last=$(git describe --tags --abbrev=0 --match 'v*' "${none[@]}" 2>/dev/null || true)
base=$("$here/version.sh"); base=${base%.*}
if [ "${1:-}" != --first ] && [ -z "$test" ] && [ -f "$here/../release-notes/$base.md" ] && [[ "$last" != "v$base."* ]]; then
  cat "$here/../release-notes/$base.md"
  exit 0
fi
# the lines of these commits, without those that were taken back
lines_of() {
  git log "$1" --no-merges --format='%B%n' | awk '
    function out() {
      if (note != "" && drop) dropped[++d] = note
      else if (note != "" && !seen[note]++) notes[++n] = note
      note = ""; on = 0
    }
    /^Changelog-drop:/ { out(); note = $0; sub(/^Changelog-drop:[ \t]*/, "", note); on = 1; drop = 1; next }
    /^Changelog:/ { out(); note = $0; sub(/^Changelog:[ \t]*/, "", note); on = 1; drop = 0; next }
    on && (/^[ \t\r]*$/ || /^[A-Z][A-Za-z-]*: /) { out() }
    on { line = $0; sub(/^[ \t]+/, "", line); note = note " " line }
    END {
      out()
      for (i = 1; i <= n; i++) {
        keep = 1
        for (k = 1; k <= d; k++) if (index(notes[i], dropped[k]) == 1) keep = 0
        if (keep) print notes[i]
      }
    }'
}
# whether one of the lines given to it begins with this
begins() { L=$1 awk 'index($0, ENVIRON["L"]) == 1 { yes = 1 } END { exit !yes }'; }
lines=$(lines_of "${last:+$last..}HEAD")
if [ "${1:-}" = --first ]; then
  while IFS= read -r l; do
    if [ -z "$l" ] || begins "$l" <<< "$lines"; then continue; fi
    if [ -n "$last" ]; then
      [ -n "${old:-}" ] || old=$(lines_of "$last")
      if begins "$l" <<< "$old"; then echo "in an older release: $l"; continue; fi
    fi
    echo "${GITHUB_ACTIONS:+::error file=.github/release-notes/first.txt::}no line of the notes begins with: $l"
    wrong=1
  done <<< "$first"
  [ -z "${wrong:-}" ] || exit 1
  echo "the order of the notes: $(grep -c . <<< "$first" || true) beginnings, no unknown one"
  exit 0
fi
[ -z "$test" ] || printf '## Test version\n\n'
if [ -z "$lines" ]; then
  # Warpzone wants at least eight words.
  echo "Small fixes and improvements inside the engine, nothing new to see this time."
else
  # what first.txt names, in its order; then what is about the whole program, then game by game; the
  # program and the players' site make headings of the names in front
  FIRST=$first awk 'BEGIN { firsts = split(ENVIRON["FIRST"], first, "\n") }
  {
    n = 1
    if ($0 ~ /^(The )?Settlers IV[:, ]/) n = 2
    else if ($0 ~ /^(The )?Settlers III[:,]/) n = 3
    else if ($0 ~ /^(The )?Settlers II[:,]/) n = 4
    else if ($0 ~ /^(The )?Settlers I[:,]/) n = 5
    else if ($0 ~ /^Widelands[:,]/) n = 6
    for (k = firsts; k > 0; k--) if (index($0, first[k]) == 1) n = k - firsts
    line[NR] = $0; part[NR] = n
  }
  END { for (n = 1 - firsts; n <= 6; n++) for (i = 1; i <= NR; i++) if (part[i] == n) print "- " line[i] }' <<< "$lines"
fi
