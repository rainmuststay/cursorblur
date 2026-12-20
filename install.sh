#!/bin/sh
set -eu

APP_VERSION="0.1.1"
DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
HOME=${HOME:?}
XDG_DATA=${XDG_DATA_HOME:-$HOME/.local/share}
XDG_CONFIG=${XDG_CONFIG_HOME:-$HOME/.config}
BIN_DIR="$HOME/.local/bin"
LIB_DIR="$HOME/.local/lib/hyprcursorblur"

if [ "$(uname -m)" != "x86_64" ]; then
    echo "This bundle is built for x86_64 Linux only." >&2
    exit 1
fi
if [ ! -f "$DIR/cursorblur.so" ] || [ ! -f "$DIR/cursorblur" ]; then
    echo "Run install.sh from the extracted release bundle (cursorblur.so and cursorblur must be next to it)." >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$LIB_DIR" "$XDG_DATA/applications" "$XDG_DATA/icons/hicolor/128x128/apps"
install -m 755 "$DIR/cursorblur.so" "$LIB_DIR/cursorblur.so"
install -m 755 "$DIR/cursorblur" "$BIN_DIR/cursorblur"
install -m 644 "$DIR/cursorblur.png" "$XDG_DATA/icons/hicolor/128x128/apps/cursorblur.png"

cat > "$XDG_DATA/applications/com.sapiens.cursorblur.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Cursor Blur
Comment=Settings for the Hyprland cursor motion blur plugin
Exec=$BIN_DIR/cursorblur
Icon=cursorblur
Terminal=false
Categories=Utility;Settings;
Keywords=Cursor;Blur;Hyprland;
EOF

CAELESTIA="$XDG_CONFIG/caelestia/hypr-user.lua"
HYPRLAND="$XDG_CONFIG/hypr/hyprland.lua"
CONFIG=""
if [ -f "$CAELESTIA" ] && grep -q -- '-- cursorblur-settings:start' "$CAELESTIA"; then
    CONFIG="$CAELESTIA"
elif [ -f "$HYPRLAND" ] && grep -q -- '-- cursorblur-settings:start' "$HYPRLAND"; then
    CONFIG="$HYPRLAND"
elif [ -f "$HYPRLAND" ]; then
    CONFIG="$HYPRLAND"
elif [ -f "$CAELESTIA" ]; then
    CONFIG="$CAELESTIA"
fi

BLOCK='-- cursorblur-settings:start
hl.plugin.load((os.getenv("HOME") or "") .. "/.local/lib/hyprcursorblur/cursorblur.so")
hl.window_rule({ match = { class = "^(cursorblur|com[.]sapiens[.]cursorblur)$" }, float = true, center = true })
hl.config({
    plugin = {
        cursorblur = {
            enabled = true,
            opacity = 50,
            min_speed = 29,
            trail_ms = 25,
            pause_fullscreen = true,
        },
    },
})
-- cursorblur-settings:end'

if [ -n "$CONFIG" ]; then
    if grep -q -- '-- cursorblur-settings:start' "$CONFIG"; then
        tmp="$CONFIG.cursorblur.tmp"
        awk '
            $0 == "-- cursorblur-settings:start" { inblock = 1 }
            inblock && $0 == "if not (hl.plugin and hl.plugin.cursorblur) then" { skip_end = 1; next }
            skip_end && $0 == "end" { skip_end = 0; next }
            skip_end { sub(/^[ \t]+/, ""); print; next }
            { print }
            $0 == "-- cursorblur-settings:end" { inblock = 0 }
        ' "$CONFIG" > "$tmp"
        mv "$tmp" "$CONFIG"
        echo "Updated existing cursorblur settings in $CONFIG"
    else
        printf '\n%s\n' "$BLOCK" >> "$CONFIG"
        echo "Added cursorblur settings to $CONFIG"
    fi
else
    echo
    echo "No ~/.config/hypr/hyprland.lua found. Add this block to your Hyprland Lua config:"
    echo "$BLOCK"
fi

if command -v hyprctl >/dev/null 2>&1 && hyprctl plugin list 2>/dev/null | grep -q 'cursorblur'; then
    echo "Plugin is already loaded in this session."
else
    echo "Reload Hyprland or log out and back in to load the plugin."
fi
echo "Installed cursorblur $APP_VERSION:"
echo "  settings app: $BIN_DIR/cursorblur"
echo "  plugin:       $LIB_DIR/cursorblur.so"
