#!/usr/bin/env bash
# Merges the newest official ZapFast release into ZFPlus.
# Exit 0 with "updated=true|false" in $GITHUB_OUTPUT; exit 1 on a conflict
# in ZapFast's own code that needs a person (or Claude) to resolve.
set -euo pipefail
cd "$(dirname "$0")/.."
# While plus/HOLD exists (its text says why), a release is merged only when it
# is named, by hand: Rendi tries it in Nightly first.
if [ -z "${1:-}" ] && [ -s plus/HOLD ]; then
  echo "Held: $(head -n 1 plus/HOLD)"
  echo "updated=false" >> "${GITHUB_OUTPUT:-/dev/null}"
  exit 0
fi
latest=${1:-$(gh api repos/crmne/zapfast/releases/latest -q .tag_name)}
current=$(tr -d ' \n' < plus/UPSTREAM)
if [ "$latest" = "$current" ]; then
  echo "Already on $current."
  echo "updated=false" >> "${GITHUB_OUTPUT:-/dev/null}"
  exit 0
fi
git remote get-url upstream >/dev/null 2>&1 || git remote add upstream https://github.com/crmne/zapfast
# ZapFast's tag under a name of its own: ZFPlus's releases have tags that read
# the same (its v0.22.2 is not ZapFast's), and git keeps the one it has.
git fetch --quiet --no-tags upstream "+refs/tags/$latest:refs/zapfast/$latest"
if ! git merge --no-edit --no-ff -m "Merge ZapFast $latest into ZFPlus" "refs/zapfast/$latest"; then
  # The version lines always clash: take ZapFast's side of the clashing lines
  # only (set-version.sh sets ours again below), and keep what ZFPlus added
  # elsewhere in the file, such as the Windows features the Enhancements use.
  for file in Cargo.toml Cargo.lock; do
    if git diff --name-only --diff-filter=U | grep -qx "$file"; then
      tmp=$(mktemp -d)
      git show ":1:$file" > "$tmp/base"
      git show ":2:$file" > "$tmp/ours"
      git show ":3:$file" > "$tmp/theirs"
      git merge-file --theirs "$tmp/ours" "$tmp/base" "$tmp/theirs"
      cp "$tmp/ours" "$file" && rm -rf "$tmp" && git add "$file"
    fi
  done
  # ZFPlus keeps its own README; ZapFast's is linked from it.
  if git diff --name-only --diff-filter=U | grep -qx README.md; then
    git checkout --ours -- README.md && git add README.md
  fi
  # ZapFast's own workflows are not run here.
  git diff --name-only --diff-filter=U | grep '^\.github/workflows/' | grep -v '/plus-' | xargs -r git rm -q --
  if [ -n "$(git diff --name-only --diff-filter=U)" ]; then
    echo "Conflicts that need resolving:"
    git diff --name-only --diff-filter=U
    git merge --abort
    exit 1
  fi
  git commit --no-edit -q
fi
# Workflows ZapFast added in this release stay out too.
for file in .github/workflows/*.yml; do
  case "$(basename "$file")" in plus-*) ;; *) git rm -q -- "$file" ;; esac
done
echo "$latest" > plus/UPSTREAM
echo 1 > plus/REVISION
version=$(plus/set-version.sh)
git add -A plus/UPSTREAM plus/REVISION Cargo.toml Cargo.lock .github/workflows
git commit -q -m "ZFPlus $version, on ZapFast $latest"
echo "Now ZFPlus $version on ZapFast $latest."
echo "updated=true" >> "${GITHUB_OUTPUT:-/dev/null}"
