#!/bin/sh
# Builds boxmux.com, the home site in docs/, and publishes it to the gh-pages branch, which
# GitHub Pages serves. The documentation is a site of its own, at docs.bahramj.com/boxmux.
#
# Usage: scripts/deploy-site.sh [--dry-run]
#   --dry-run  build and make the commit, naming it, but do not push it.
set -eu

dry_run=false
case "${1:-}" in
    --dry-run) dry_run=true ;;
    "") ;;
    *) echo "usage: $0 [--dry-run]" >&2; exit 2 ;;
esac

cd "$(dirname "$0")/.."
[ -z "$(git status --porcelain docs)" ] || {
    echo "deploy-site: docs/ has uncommitted changes" >&2
    exit 1
}
source_commit=$(git rev-parse --short HEAD)

(cd docs && npm ci && npm run build:home)

git fetch --quiet origin gh-pages
published=$(git rev-parse FETCH_HEAD)

# The branch holds the built files alone, so its commit is made from them, in an index of its own.
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
tree=$(
    export GIT_INDEX_FILE="$scratch/index"
    git --work-tree=docs/build/home add --all --force .
    git write-tree
)
if [ "$tree" = "$(git rev-parse "$published^{tree}")" ]; then
    echo "deploy-site: the site is unchanged"
    exit 0
fi
commit=$(git commit-tree "$tree" -p "$published" -m "boxmux.com from $source_commit")
if $dry_run; then
    echo "dry run: committed as $commit; not pushed"
else
    git push origin "$commit:refs/heads/gh-pages"
    echo "deploy-site: published; GitHub Pages serves it at https://boxmux.com once it has built it"
fi
