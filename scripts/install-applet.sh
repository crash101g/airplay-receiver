#!/usr/bin/env bash
#
# install-applet.sh — optional COSMIC panel applet for AirPlay Receiver.
#
# Builds the Rust applet in applet/ and installs it for your user (no sudo),
# then adds it to the right side of the COSMIC top panel. AirPlay Receiver
# works fine without it. Needs Pop!_OS COSMIC, and Rust from https://rustup.rs.
#
# Usage:
#   ./scripts/install-applet.sh             # build, install, add to the panel
#   ./scripts/install-applet.sh --no-panel  # don't touch the panel's layout
#   ./scripts/install-applet.sh --remove    # take it off the panel, uninstall it
#
set -euo pipefail

info() { printf '\033[36m•\033[0m %s\n' "$*"; }
warn() { printf '\033[33m!\033[0m %s\n' "$*"; }
die()  { printf '\033[31merror:\033[0m %s\n' "$*" >&2; exit 1; }

APP_ID="org.popos.AirPlayReceiverApplet"
BIN="airplay-receiver-applet"
RUST_MIN="1.93"
PREFIX="${PREFIX:-$HOME/.local}"
SRC_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APPLET_DIR="$SRC_DIR/applet"
DESKTOP="$PREFIX/share/applications/$APP_ID.desktop"
PANEL_REL="cosmic/com.system76.CosmicPanel.Panel/v1/plugins_wings"
PANEL_USER="${XDG_CONFIG_HOME:-$HOME/.config}/$PANEL_REL"
PANEL_SYSTEM="${COSMIC_SYSTEM_DIR:-/usr/share}/$PANEL_REL"

# panel add|remove — edit the list of applets at the panel's two ends, stored
# as Some(([left…], [right…])). The panel notices the change by itself.
# Anything that doesn't look like that is left alone (exit status 1).
panel() {
  python3 -I - "$1" "$APP_ID" "$PANEL_USER" "$PANEL_SYSTEM" <<'PY'
import os, re, sys

action, app, user, system = sys.argv[1:]

def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except FileNotFoundError:
        return None

text = read(user)
if text is None:
    if action == "remove":
        sys.exit(0)             # the default layout doesn't have the applet
    text = read(system)
if text is None:
    sys.exit("no panel layout found")

ITEMS = r'\[\s*((?:"[^"\\]*"\s*,?\s*)*)\]'
m = re.fullmatch(r'\s*Some\(\(\s*' + ITEMS + r'\s*,\s*' + ITEMS + r'\s*,?\s*\)\)\s*', text)
if not m:
    sys.exit("unexpected panel layout")
left, right = (re.findall(r'"([^"]*)"', g) for g in m.groups())

if action == "add":
    if app in left + right:
        sys.exit(0)             # already there: keep it where the user put it
    right.insert(0, app)
else:
    if app not in left + right:
        sys.exit(0)
    left, right = ([a for a in side if a != app] for side in (left, right))

def ron(items):
    return "[\n" + "".join(f'    "{a}",\n' for a in items) + "]"

os.makedirs(os.path.dirname(user), exist_ok=True)
with open(user + ".tmp", "w", encoding="utf-8") as f:
    f.write(f"Some(({ron(left)}, {ron(right)}))")
os.replace(user + ".tmp", user)
PY
}

add_to_panel=1
case "${1:-}" in
  "") ;;
  --no-panel) add_to_panel=0 ;;
  --remove)
    panel remove || warn "Couldn't edit the panel. Remove the applet in Settings → Desktop → Panel."
    rm -f "$PREFIX/bin/$BIN" "$DESKTOP"
    info "Removed the COSMIC applet. AirPlay Receiver itself is still installed."
    exit 0 ;;
  -h|--help) sed -n '3,13p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  *) die "unknown option '$1'. Run $0 --help." ;;
esac

# ---- 1. what the build needs ------------------------------------------------
command -v cosmic-panel >/dev/null 2>&1 \
  || die "this applet is only for the COSMIC desktop, and cosmic-panel isn't installed here."
# rustup installs here, and a shell opened earlier may not have it on PATH yet.
command -v cargo >/dev/null 2>&1 || PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null 2>&1 \
  || die "Rust isn't installed. Get it from https://rustup.rs, then run this again."
rust="$(rustc --version | awk '{print $2}')"
if [ "$(printf '%s\n' "$RUST_MIN" "$rust" | sort -V | head -n1)" != "$RUST_MIN" ]; then
  die "Rust $rust is too old; the applet needs $RUST_MIN or newer. Run: rustup update"
fi
if ! pkg-config --exists xkbcommon wayland-client 2>/dev/null; then
  info "Installing build libraries via apt (needs sudo)…"
  sudo apt install -y build-essential pkg-config libxkbcommon-dev libwayland-dev
fi

# ---- 2. build and install ---------------------------------------------------
info "Building the applet (the first build downloads and compiles a lot)…"
(cd "$APPLET_DIR" && cargo build --release --locked)

install -d "$PREFIX/bin" "$PREFIX/share/applications"
install -m 0755 "${CARGO_TARGET_DIR:-$APPLET_DIR/target}/release/$BIN" "$PREFIX/bin/"
# Full path: the panel's PATH doesn't always include ~/.local/bin.
sed "s|^Exec=.*|Exec=\"$PREFIX/bin/$BIN\"|" \
  "$APPLET_DIR/resources/$APP_ID.desktop" > "$DESKTOP.tmp"
mv "$DESKTOP.tmp" "$DESKTOP"
info "Installed $PREFIX/bin/$BIN"

# Older background receivers open the app over the mirror even with the applet.
helper="$PREFIX/bin/airplay-receiver-service"
[ -x "$helper" ] || helper="$(command -v airplay-receiver-service || true)"
if [ -n "$helper" ] && ! grep -q 'airplay-receiver-applet' "$helper"; then
  warn "Your AirPlay Receiver is older than this applet: the app window may cover the mirrored screen."
  warn "Update it with ./scripts/install.sh, then turn the receiver off and on again."
fi

# ---- 3. put it on the panel -------------------------------------------------
if [ "$add_to_panel" = 1 ] && panel add; then
  info "Added to the right side of the top panel. If it doesn't show up, log out and back in."
else
  info "To show it: Settings → Desktop → Panel → Configure panel applets → Add applet → AirPlay Receiver"
fi
