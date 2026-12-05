#!/usr/bin/env bash
# verify_cvars.sh — check that console-variable names are registered in an ASA game binary.
#
# Purpose: enforce development rule 4 ("Never invent console variables"). Every cvar that FO
# proposes to set must first pass this check against the CURRENT shipping ArkAscended.exe.
#
# What it proves:   the cvar NAME string is compiled into the shipping executable
#                   (UE registers cvar names as UTF-16 TEXT() literals).
# What it does NOT prove:
#   - that the cvar is settable in a Shipping build (ECVF_Cheat cvars are ignored in Shipping),
#   - that it is settable at runtime (ECVF_ReadOnly cvars are startup-only),
#   - that it has any visual or performance effect in ASA,
#   - that ASA/BattlEye/servers permit changing it.
# Those require the in-game experiments in planning/TASKS.md.
#
# Usage:
#   tools/verify_cvars.sh <path/to/ArkAscended.exe> <cvar-list.txt> [> report.md]
# cvar-list.txt: one cvar name per line; blank lines and lines starting with '#' are ignored.
#
# Read-only: never modifies the game binary.
set -euo pipefail

exe="${1:?usage: verify_cvars.sh <ArkAscended.exe> <cvar-list.txt>}"
list="${2:?usage: verify_cvars.sh <ArkAscended.exe> <cvar-list.txt>}"
command -v strings >/dev/null || { echo "error: 'strings' (binutils) is required" >&2; exit 2; }
[ -r "$exe" ] || { echo "error: cannot read $exe" >&2; exit 2; }

tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
strings -n 4 -e l "$exe" > "$tmp/u16.txt"

ver="$(grep -m1 -E '^[0-9]+\.[0-9]+\.[0-9]+-[0-9]+\+\+\+' "$tmp/u16.txt" || true)"; ver="${ver:-unknown}"
echo "# cvar registration check"
echo
echo "- Binary: \`$(basename "$exe")\` ($(stat -c %s "$exe") bytes, mtime $(date -u -r "$exe" +%Y-%m-%dT%H:%MZ))"
echo "- Engine version string: \`$ver\`"
echo "- Generated: $(date -u +%Y-%m-%dT%H:%MZ) by tools/verify_cvars.sh"
echo
echo "| cvar | registered (exact, case-insensitive) |"
echo "|---|---|"
found=0; missing=0
while IFS= read -r c || [ -n "$c" ]; do
  c="${c%%#*}"; c="$(echo "$c" | xargs)"; [ -z "$c" ] && continue
  if grep -q -i -x -F -- "$c" "$tmp/u16.txt"; then
    echo "| \`$c\` | yes |"; found=$((found+1))
  else
    near="$(grep -i -F -- "$c" "$tmp/u16.txt" | grep -E '^[A-Za-z]+\.[A-Za-z0-9_.]+$' | sort -u | head -3 | sed 's/.*/`&`/' | paste -sd ',' - || true)"
    echo "| \`$c\` | **NO**${near:+ — similar: $near} |"; missing=$((missing+1))
  fi
done < "$list"
echo
echo "Registered: $found. Not found: $missing."
