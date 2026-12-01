#!/bin/sh
# Checks that every page of the documentation answers a direct load on the published site: for
# each page in docs/src/content (a folder's index.md is the folder's page), BASE/docs/<page>
# answers 200 at BASE/docs/<page>/, where the site puts it, once the host has sent the browser on
# from the address without the slash. Names each page that does not, and exits 1 if any.
#
# Usage: scripts/check-docs-site.sh [BASE]   (default https://boxmux.com)
set -eu

base="${1:-https://boxmux.com}"
base="${base%/}"
cd "$(dirname "$0")/../docs/src/content"

# Each page's path on the site: docs/<page>, and docs for the top index.md.
paths=$(find . -name '*.md' | sed -e 's|^\./|docs/|' -e 's|\.md$||' -e 's|/index$||' | sort)
[ -n "$paths" ] || { echo "check-docs-site: docs/src/content holds no page" >&2; exit 2; }

failed=0
checked=0
for path in $paths; do
    answer=$(curl -sS -L --max-time 30 -o /dev/null -w '%{http_code} %{url_effective}' "$base/$path") \
        || answer="no answer"
    checked=$((checked + 1))
    if [ "$answer" != "200 $base/$path/" ]; then
        echo "check-docs-site: $base/$path answers $answer, not 200 at $base/$path/" >&2
        failed=$((failed + 1))
    fi
done
if [ "$failed" -ne 0 ]; then
    echo "check-docs-site: $failed of $checked pages do not answer a direct load" >&2
    exit 1
fi
echo "check-docs-site: all $checked pages answer a direct load at $base"
