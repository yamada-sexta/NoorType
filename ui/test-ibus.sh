#!/bin/sh
# Run the IBus client and panel on a disposable display, bus and profile.
set -eu
cd "$(dirname "$0")"
profile=$(mktemp -d)
trap 'rm -rf "$profile"' EXIT
unset WAYLAND_DISPLAY IBUS_ADDRESS IBUS_ADDRESS_FILE DBUS_SESSION_BUS_ADDRESS
export NOORTYPE_TEST_PROFILE="$profile" HOME="$profile" XDG_RUNTIME_DIR="$profile/run" XDG_CONFIG_HOME="$profile/config"
export XDG_DATA_HOME="$profile/data" XDG_CACHE_HOME="$profile/cache"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME"
export GDK_BACKEND=x11 NO_AT_BRIDGE=1
xvfb-run -a -s '-screen 0 800x640x24' dbus-run-session -- /usr/bin/python3 test_ibus.py
