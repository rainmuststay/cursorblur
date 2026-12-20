# Cursor Blur

Afterimage motion blur for the Hyprland mouse cursor: fading copies of your real cursor are drawn along its recent path, with a small GTK settings app to tune it live.

This bundle combines the Hyprland plugin [hyprcursorblur](https://github.com/gravesxe/hyprcursorblur) by gravesxe with a settings app. The effect itself is a Linux port of the Windows [CursorMotionBlur](https://github.com/sidlikesgrapess/CursorMotionBlur) mod.

![Settings window](docs/settings.png)

## What it does

- Uses your real cursor theme, size, shape and hotspot.
- Dense, faint copies along the path read as a blur instead of separate ghosts.
- Optional pause while a monitor shows a fullscreen app.
- Settings app applies changes live with `hyprctl eval` and saves them in your Hyprland Lua config.
- Plugin draws inside the compositor, above windows and bars, with no extra frame lag.

## Requirements

- Hyprland **0.57.2** (x86_64) - the bundled plugin is built against that exact Hyprland ABI and refuses to load on other versions.
- Hyprland **Lua config** at `~/.config/hypr/hyprland.lua` (or the Caelestia `~/.config/caelestia/hypr-user.lua`).
- GTK3 runtime libraries for the settings app.

Hyprland updates change plugin internals. When you update Hyprland, rebuild the plugin from [gravesxe/hyprcursorblur](https://github.com/gravesxe/hyprcursorblur) with the matching headers.

## Install

Download the latest `cursorblur-v0.1.1-linux-x86_64.tar.gz` from Releases, then:

```sh
tar xzf cursorblur-v0.1.1-linux-x86_64.tar.gz
cd cursorblur-v0.1.1-linux-x86_64
./install.sh
```

The installer puts:

- `~/.local/lib/hyprcursorblur/cursorblur.so` - Hyprland plugin
- `~/.local/bin/cursorblur` - settings app
- `~/.local/share/applications/com.sapiens.cursorblur.desktop` - app launcher entry
- `~/.local/share/icons/hicolor/128x128/apps/cursorblur.png` - icon

It appends a `-- cursorblur-settings:start/end` block to `~/.config/hypr/hyprland.lua` (or Caelestia's `hypr-user.lua`) that loads the plugin and holds the settings. Then reload Hyprland or log out and back in.

**Updating from v0.1.0:** re-run `./install.sh` from the new bundle. It removes the guarded `hl.plugin.load` wrapper that could crash Hyprland 0.57.2 on reload, while keeping your saved values.

Launch **Cursor Blur** from your app launcher, or run:

```sh
cursorblur
```

## Settings

| Setting | Default | Range | Meaning |
|---|---|---|---|
| Enabled | on | on/off | Draw the blur |
| Opacity | 50% | 1–100 | How solid the blur is behind the pointer |
| Trail length | 25 ms | 10–150 | How far back in time the blur reaches |
| Minimum speed | 29 cm/s | 0–100 | No blur below this speed; 0 = always blur |
| Pause in fullscreen | on | on/off | No blur on a monitor showing a fullscreen window |

The app reads live values from `hyprctl getoption`, applies changes immediately with `hyprctl eval`, and saves them into the managed block in your config. **Reset defaults** restores the values above.

## Uninstall

From the extracted bundle (or the repository checkout):

```sh
./uninstall.sh
```

This removes the installed files and the config block. Log out or unload the plugin to remove it from the running compositor.

## Build

Settings app:

```sh
cargo build --release
```

Plugin (against your running Hyprland's headers):

```sh
git clone https://github.com/gravesxe/hyprcursorblur
cd hyprcursorblur
make all
```

## Credits

- Windows original: sidlikesgrapess - [CursorMotionBlur](https://github.com/sidlikesgrapess/CursorMotionBlur)
- Hyprland plugin: gravesxe - [hyprcursorblur](https://github.com/gravesxe/hyprcursorblur)
- Settings app and packaging: rainmuststay

## License

Public domain ([Unlicense](LICENSE)).
