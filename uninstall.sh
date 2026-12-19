#!/bin/sh
set -eu

HOME=${HOME:?}
XDG_DATA=${XDG_DATA_HOME:-$HOME/.local/share}
XDG_CONFIG=${XDG_CONFIG_HOME:-$HOME/.config}

rm -f "$HOME/.local/bin/cursorblur"
rm -f "$HOME/.local/lib/hyprcursorblur/cursorblur.so"
rmdir "$HOME/.local/lib/hyprcursorblur" 2>/dev/null || true
rm -f "$XDG_DATA/applications/com.sapiens.cursorblur.desktop"
rm -f "$XDG_DATA/icons/hicolor/128x128/apps/cursorblur.png"

for CONFIG in "$XDG_CONFIG/caelestia/hypr-user.lua" "$XDG_CONFIG/hypr/hyprland.lua"; do
    [ -f "$CONFIG" ] || continue
    if grep -q -- '-- cursorblur-settings:start' "$CONFIG"; then
        awk '
            $0 == "-- cursorblur-settings:start" { skip = 1; next }
            $0 == "-- cursorblur-settings:end" { skip = 0; next }
            !skip
        ' "$CONFIG" > "$CONFIG.tmp"
        mv "$CONFIG.tmp" "$CONFIG"
        echo "Removed cursorblur block from $CONFIG"
    fi
done

echo "Uninstalled cursorblur. Unload the plugin or log out to remove it from the running compositor."
