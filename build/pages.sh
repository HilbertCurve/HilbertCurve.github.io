#!/bin/sh
# Trunk post_build hook: writes one HTML file per route so GitHub Pages serves
# every page with a 200 status and its own <title>/description. The pages are
# copies of the built index.html (the app still renders client-side). Routes
# come from the manifest build/main.rs writes.
set -eu

manifest="target/site-pages-${TRUNK_PROFILE}.tsv"
index="$TRUNK_STAGING_DIR/index.html"
[ -f "$manifest" ] || { echo "pages.sh: missing $manifest" >&2; exit 1; }

tab=$(printf '\t')
count=0
while IFS="$tab" read -r path title desc; do
    mkdir -p "$TRUNK_STAGING_DIR$path"
    # ENVIRON (not -v) so backslashes in values are taken literally.
    T="$title" D="$desc" awk '
        function splice(line, re, repl) {
            if (match(line, re)) return substr(line, 1, RSTART - 1) repl substr(line, RSTART + RLENGTH)
            return line
        }
        {
            $0 = splice($0, "<title>[^<]*</title>", "<title>" ENVIRON["T"] "</title>")
            $0 = splice($0, "<meta name=\"description\" content=\"[^\"]*\"", "<meta name=\"description\" content=\"" ENVIRON["D"] "\"")
            print
        }' "$index" > "$TRUNK_STAGING_DIR$path/index.html"
    count=$((count + 1))
done < "$manifest"

# Anything else (unknown URLs) falls back to the app, which shows its 404 page.
cp "$index" "$TRUNK_STAGING_DIR/404.html"
touch "$TRUNK_STAGING_DIR/.nojekyll"
echo "pages.sh: wrote $count page(s) + 404.html"
