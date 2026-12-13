#!/usr/bin/env bash
# Builds FloppaCrosshair.exe and puts it with version.json into updates/ (served by Cloudflare Pages at
# https://floppacrosshair.pages.dev), then rebuilds the website. Usage: ./release.sh "what changed, in plain language"
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --target x86_64-pc-windows-gnu
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
mkdir -p updates
cp target/x86_64-pc-windows-gnu/release/FloppaCrosshair.exe updates/FloppaCrosshair.exe
SHA=$(sha256sum updates/FloppaCrosshair.exe | cut -d' ' -f1)
NOTES=${1:-""}
DATE=$(TZ=Europe/Berlin date +%F)
python3 - "$VER" "$SHA" "$NOTES" "$DATE" <<'PY'
import json, sys, os
v, sha, notes, date = sys.argv[1:5]
json.dump({"version": v, "sha256": sha, "file": "FloppaCrosshair.exe", "notes": notes, "date": date}, open("updates/version.json", "w"), indent=2)
path = "updates/changelog.json"
log = json.load(open(path)) if os.path.exists(path) else []
log = [e for e in log if e.get("version") != v]
log.insert(0, {"version": v, "date": date, "notes": notes})
json.dump(log, open(path, "w"), indent=1, ensure_ascii=False)
PY
python3 tools/build_site.py
python3 tools/seo_check.py updates
python3 tools/csp_check.py --lint updates
echo "released $VER  sha256 $SHA"
