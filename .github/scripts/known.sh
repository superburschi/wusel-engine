#!/usr/bin/env bash
# What does GitHub know about this very commit already? For the workflow "CI", so that nothing is
# done twice: the results are shown at the commit, wherever they were made.
#   known.sh >> "$GITHUB_OUTPUT"
#     programs=yes   "Programs" has built and tested it on a working branch (it is waited for if it is
#                    just running), or found a mistake: that is as red at this commit as it would be here
#     packages=yes   "Candidate" builds or has built its packages for all systems
#     all=yes        both; or the push has only changed texts for people since the commit $BEFORE
# Nothing is said about what nobody has done, or what was cancelled. Needs GH_TOKEN, GITHUB_REPOSITORY
# and GITHUB_SHA. What it has to say to people goes to stderr.
set -euo pipefail
at=repos/$GITHUB_REPOSITORY/actions
say() { echo "$*" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}" >&2; }
# the newest run of workflow $1 for this commit that was not cancelled: "<number> <state> <address>"
# (no answer, or a workflow that GitHub does not know yet: nothing is known)
run() {
  local r
  r=$(gh api "$at/workflows/$1/runs?head_sha=$GITHUB_SHA&per_page=20" --jq \
    '[.workflow_runs[] | select(.conclusion != "cancelled")][0] | select(. != null) | "\(.id) \(.status) \(.html_url)"') || r=
  echo "$r"
}

# (forced pushes and new branches have no such commit before them: then this says nothing)
if [ -n "${BEFORE//0/}" ] && changed=$(gh api "repos/$GITHUB_REPOSITORY/compare/$BEFORE...$GITHUB_SHA" \
  --jq 'select(.status == "ahead") | .files[].filename') && [ -n "$changed" ] &&
  ! grep -qvE '^(README\.md|AGENTS\.md|art/.*README\.md)$' <<< "$changed"; then
  say "Only texts for people have changed: nothing is built"
  printf '%s=yes\n' programs packages all
  exit 0
fi

programs= packages=
r=$(run candidate.yml)
[ -z "$r" ] || { packages=yes; say "Its packages are those of the candidate: ${r##* }"; }

for _ in $(seq "${KNOWN_TRIES:-90}"); do
  r=$(run programs.yml)
  case $r in '' | *" completed "*) break ;; esac
  echo "waits for ${r##* }" >&2
  sleep "${KNOWN_PAUSE:-30}"
done
case $r in
*" completed "*)
  # (on a working branch the run as a whole is always good, its jobs say how it was)
  jobs=$(gh api "$at/runs/${r%% *}/jobs?per_page=50" --jq '.jobs[] | "\(.name) \(.conclusion)"')
  echo "$jobs" >&2
  of() { sed -n "s/^$1 //p" <<< "$jobs"; }
  case "$(of build) $(of tests)" in
  "success success") programs=yes; say "Its programs and tests are good: ${r##* }" ;;
  "success failure" | "failure "*)
    programs=yes
    # (once is enough: the job that found it is red at this commit)
    echo "::error title=The tests are not good::build: $(of build), tests: $(of tests). They are not run again here, see ${r##* }" >&2
    say "**Its programs or tests are not good** (build: $(of build), tests: $(of tests)): ${r##* }" ;;
  *) say "\"Programs\" did not get to the end: all of it runs here" ;;
  esac ;;
'') say "This commit has not been on a working branch: programs and tests run here" ;;
*) say "\"Programs\" is still running after a long time: all of it runs here" ;;
esac
echo "programs=$programs"
echo "packages=$packages"
[ -z "$programs" ] || [ -z "$packages" ] || echo "all=yes"
