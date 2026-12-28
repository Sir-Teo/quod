#!/bin/bash
# After a merge: which lines of the lists that merge by themselves (.gitattributes) did one side take out, and they are there
# all the same, as they were or as the other side has changed them?
#     scripts/gone.sh BASE OURS THEIRS             the result is what lies in the folder now
#     scripts/gone.sh BASE OURS THEIRS RESULT      the result is this commit
# After a merge that is committed: scripts/gone.sh "$(git merge-base HEAD^1 HEAD^2)" HEAD^1 HEAD^2
# It only prints. Whoever joins decides about each line.
set -eu
[ $# -eq 3 ] || [ $# -eq 4 ] || { sed -n '2,7s/^# //p' "$0"; exit 2; }
cd "$(dirname "$0")/.."
for c in "$@"; do git rev-parse -q --verify "$c^{commit}" > /dev/null || { echo "There is no commit $c" >&2; exit 2; }; done
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
of() { git show "$1:$2" 2> /dev/null || true; }
awk '$2 == "merge=union" {print $1}' .gitattributes | while IFS= read -r f; do
    of "$1" "$f" > "$t/base"; of "$2" "$f" > "$t/ours"; of "$3" "$f" > "$t/theirs"
    if [ $# -eq 4 ]; then of "$4" "$f" > "$t/result"; else cat "$f" > "$t/result"; fi
    # The places where the two sides met, with what stood there before
    { git merge-file -p --diff3 "$t/ours" "$t/base" "$t/theirs" || true; } > "$t/met"
    awk -v f="$f" '
        function say(who, l, what) { if (!said[l]++) printf "%s: %s took out\n    %s\n%s", f, who, l, what }
        function added(v, n,   k, s) { for (k = 1; k <= n; k++) if (!(v[k] in was)) s = s "        " v[k] "\n"; return s }
        FILENAME ~ /\/base$/   { base[++nb] = $0; next }
        FILENAME ~ /\/ours$/   { ours[$0]; next }
        FILENAME ~ /\/theirs$/ { theirs[$0]; next }
        FILENAME ~ /\/result$/ { result[$0]; next }
        /^<<<<<<< /            { at = 1; no = nw = nt = 0; split("", was); next }
        at && /^\|\|\|\|\|\|\| / { at = 2; next }
        at && /^=======$/      { at = 3; next }
        at == 3 && /^>>>>>>> / {
            at = 0; x = added(o, no); y = added(h, nt)
            for (k = 1; k <= nw; k++) if (w[k] !~ /^[ \t]*$/ && !(w[k] in ours) && !(w[k] in theirs)) {
                if (y == "") say("THEIRS", w[k], "  and OURS has changed it to\n" x)
                else if (x == "") say("OURS", w[k], "  and THEIRS has changed it to\n" y)
                else say("each side", w[k], "  OURS has there\n" x "  THEIRS has there\n" y)
            }
            next
        }
        at == 1 { o[++no] = $0 }
        at == 2 { w[++nw] = $0; was[$0] }
        at == 3 { h[++nt] = $0 }
        END {
            for (k = 1; k <= nb; k++) { l = base[k]
                if (l !~ /^[ \t]*$/ && l in result && !(l in ours && l in theirs)) say(l in theirs ? "OURS" : l in ours ? "THEIRS" : "each side", l, "  and it is there again\n") }
        }' "$t/base" "$t/ours" "$t/theirs" "$t/result" "$t/met"
done
