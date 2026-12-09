#!/usr/bin/env bash
# ZFPlus Nightly: records how ZFPlus main was merged with ZapFast's main
# branch, so the plus-nightly workflow can merge the same way every night
# without that merge ever reaching main.
#
# Usage: plus/nightly-record.sh <resolved merge commit>
#
# The commit is a local merge whose first parent is ZFPlus main as pushed
# and whose second parent is the ZapFast main commit it merges, with every
# conflict resolved and the code ported until `cargo test --lib --features
# demo` passes. Never push it. This script writes:
#
#   plus/nightly/rr-cache/  git rerere's record of each conflicted file:
#                           the workflow replays it during the merge.
#   plus/nightly/port.patch what the files that merged cleanly still need
#                           (an API ZapFast renamed, for example): the
#                           workflow applies it after the merge.
#   plus/nightly/BASE       the two commits the record was made from.
#
# Then commit plus/nightly on main. When ZapFast main moves on and the
# nightly reports conflicts again, merge the same way, resolve what is new,
# and run this again. Once a ZapFast release brings the same changes to
# main (the Stable merge), the records stop being needed: the workflow skips
# a patch that is already in, and plus/nightly can be deleted.
set -euo pipefail

resolved=$(git rev-parse --verify "${1:?usage: $0 <resolved merge commit>}^{commit}")
ours=$(git rev-parse "$resolved^1")
theirs=$(git rev-parse "$resolved^2")
top=$(git rev-parse --show-toplevel)
cache="$(cd "$(git rev-parse --git-common-dir)" && pwd)/rr-cache"
work=$(mktemp -d)
trap 'git -C "$top" worktree remove --force "$work" >/dev/null 2>&1 || rm -rf "$work"' EXIT

# Paths the workflow settles on its own, or that hold the record itself.
skip() {
  case "$1" in
    README.md | .github/* | plus/nightly/*) return 0 ;;
    *) return 1 ;;
  esac
}

rm -rf "$cache"
git worktree add --quiet --detach "$work" "$ours"
cd "$work"
git config rerere.enabled true
if git -c user.name=record -c user.email=record@invalid merge --quiet --no-edit --no-ff "$theirs" >/dev/null 2>&1; then
  echo "ZapFast main merges cleanly: no rerere records needed."
fi
for file in $(git diff --name-only --diff-filter=U); do
  if skip "$file"; then
    if git cat-file -e "$resolved:$file" 2>/dev/null; then
      git checkout "$resolved" -- "$file"
    else
      git rm --quiet -- "$file"
    fi
  else
    git checkout "$resolved" -- "$file"
    echo "recorded: $file"
  fi
done
# Records the resolutions just put in place. A second pass records a variant
# the first left without its postimage (two files with the same conflict).
git rerere
git rerere
git add -A

record="$top/plus/nightly"
rm -rf "$record/rr-cache"
mkdir -p "$record/rr-cache"
for entry in "$cache"/*/; do
  [ -f "$entry/postimage" ] || continue
  name=$(basename "$entry")
  mkdir -p "$record/rr-cache/$name"
  # Each variant: files whose conflicts read the same (Cargo.toml's and
  # Cargo.lock's version line) share an entry, as preimage.N/postimage.N.
  for post in "$entry"/postimage*; do
    pre="$entry/pre${post##*/post}"
    [ -f "$pre" ] && cp "$pre" "$post" "$record/rr-cache/$name/"
  done
done

merged=$(git write-tree)
git diff --binary "$merged" "$resolved" -- . \
  ':(exclude)README.md' ':(exclude).github' ':(exclude)plus/nightly' > "$record/port.patch"
printf 'ZFPlus main %s\nZapFast main %s\n' "$ours" "$theirs" > "$record/BASE"
echo "rerere records: $(find "$record/rr-cache" -name postimage | wc -l), port patch: $(grep -c '^diff --git' "$record/port.patch" || true) files."
