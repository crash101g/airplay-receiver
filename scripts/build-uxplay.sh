#!/usr/bin/env bash
#
# build-uxplay.sh — build and install the latest UxPlay from source.
#
# Pop!_OS / Ubuntu ships UxPlay 1.68.2 (Dec 2023). Newer iPhones/iOS use a
# revised AirPlay clock-sync that 1.68 mishandles, producing endless
# "invalid ntp_time < gst_video_pipeline_base_time" errors and no video.
# The current UxPlay (1.74) reworked that timing code. This script builds it
# and installs it to /usr/local/bin, which takes precedence over the apt copy.
#
# Safe to re-run. Needs sudo for dependencies and the final install.
#
set -euo pipefail

info() { printf '\033[36m•\033[0m %s\n' "$*"; }
warn() { printf '\033[33m!\033[0m %s\n' "$*"; }
die()  { printf '\033[31merror:\033[0m %s\n' "$*" >&2; exit 1; }

REPO="https://github.com/FDH2/UxPlay.git"
# Pinned UxPlay commit (1.74): we build and install this as root, so never take
# whatever happens to be on UxPlay's main branch. Keep in sync with
# packaging/build-deb.sh. Override with UXPLAY_REF=<commit> to test another.
UXPLAY_REF="${UXPLAY_REF:-28ed70a9876fe3f5864479f4e0d07abe4678383a}"
SRC="${HOME}/.cache/uxplay-easy/UxPlay"

# Our patches: next to this script in the repo, or where install.sh put them.
SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
PATCH_DIR=""
for d in "$SCRIPT_DIR/../patches" \
         "$SCRIPT_DIR/../share/airplay-receiver/patches"; do
  if [ -d "$d" ]; then PATCH_DIR="$(cd "$d" && pwd)"; break; fi
done

# Run from a directory that is guaranteed to exist. If this script is launched
# from a folder that was just deleted, the shell's CWD is gone and git/cmake
# fail with "Unable to read current working directory".
cd "$HOME" 2>/dev/null || cd / || true

# ---- 1. build dependencies -------------------------------------------------
info "Installing build dependencies (needs sudo)…"
sudo apt update
sudo apt install -y \
  cmake build-essential \
  libssl-dev libplist-dev libavahi-compat-libdnssd-dev \
  libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  gstreamer1.0-plugins-bad gstreamer1.0-libav gstreamer1.0-vaapi

# ---- 2. fetch the pinned source ------------------------------------------
if [ ! -d "$SRC/.git" ]; then
  info "Setting up a UxPlay checkout at $SRC"
  rm -rf "$SRC"
  mkdir -p "$SRC"
  git -C "$SRC" init -q
  git -C "$SRC" remote add origin "$REPO"
fi
info "Fetching UxPlay ${UXPLAY_REF:0:12}…"
git -C "$SRC" fetch -q --depth 1 origin "$UXPLAY_REF"
# Throw away any earlier build's patches or edits before checking out.
git -C "$SRC" checkout -q --force --detach FETCH_HEAD
git -C "$SRC" clean -qfdx

# ---- 2b. patches (double-click toggles fullscreen) -------------------------
# The same patch files the .deb uses, so the two builds can't drift apart.
if [ -n "$PATCH_DIR" ]; then
  for p in "$PATCH_DIR"/*.patch; do
    [ -e "$p" ] || continue
    git -C "$SRC" apply "$p" || die "patch $(basename "$p") does not apply to UxPlay ${UXPLAY_REF:0:12}"
    info "Applied $(basename "$p")"
  done
else
  warn "Patches not found; building plain UxPlay (F11 still toggles fullscreen)."
fi

# ---- 3. build --------------------------------------------------------------
info "Building…"
cmake -B "$SRC/build" -S "$SRC" -DCMAKE_BUILD_TYPE=Release
cmake --build "$SRC/build" -j "$(nproc)"

# ---- 4. install ------------------------------------------------------------
info "Installing to /usr/local (needs sudo)…"
sudo cmake --install "$SRC/build"
sudo ldconfig || true
hash -r 2>/dev/null || true

# ---- 5. verify -------------------------------------------------------------
newbin="$(command -v uxplay || true)"
built_ver="$("$newbin" -v 2>/dev/null | head -1 || true)"
info "uxplay now resolves to: ${newbin:-not found}"
info "version: ${built_ver:-unknown}"

if [ "$newbin" != "/usr/local/bin/uxplay" ]; then
  warn "PATH still points at $newbin, not the new /usr/local/bin/uxplay."
  warn "Open a new terminal, or run:  hash -r"
  warn "If it persists, the apt copy is shadowing it — remove it with:  sudo apt remove uxplay"
fi

cat <<EOF

Done. Test mirroring with:
  uxplay -n test
If video now plays (no "invalid ntp_time" spam), you're fixed — use the app as normal.
EOF
