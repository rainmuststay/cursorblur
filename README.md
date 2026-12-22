<div align="center"><img src="docs/banner.svg" width="100%" alt="Cursor Blur"/></div>

<div align="center">

![Hyprland 0.57.2](https://img.shields.io/badge/Hyprland%200.57.2-d3869b?style=for-the-badge) ![GTK3](https://img.shields.io/badge/GTK3-7caea3?style=for-the-badge) ![x86_64](https://img.shields.io/badge/x86_64-f1e9da?style=for-the-badge)

</div>

**Cursor Blur** draws a trail of fading copies of your actual pointer. Change the effect while you move the mouse, then save it in your Hyprland configuration.

<div align="center"><img src="docs/settings.png" alt="Cursor Blur settings window"/></div>

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="features"></a>
<div align="center"><img src="docs/title-features.svg" alt="Features"/></div>

<table>
<tr>
<td width="33%" align="center" valign="top"><h3>Your cursor</h3><p>The plugin follows your theme, size, shape and hotspot.</p></td>
<td width="33%" align="center" valign="top"><h3>Live controls</h3><p>Adjust the trail with the GTK app. It applies changes through <code>hyprctl eval</code>.</p></td>
<td width="33%" align="center" valign="top"><h3>Fullscreen pause</h3><p>Turn off blur on the monitor running a fullscreen app.</p></td>
</tr>
</table>

The plugin draws directly in the compositor, above windows and bars.

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="requirements"></a>
<div align="center"><img src="docs/title-requirements.svg" alt="Requirements"/></div>

- Hyprland **0.57.2** (x86_64) - the bundled plugin is built against that exact Hyprland ABI and refuses to load on other versions.
- Hyprland **Lua config** at `~/.config/hypr/hyprland.lua` (or the Caelestia `~/.config/caelestia/hypr-user.lua`).
- GTK3 runtime libraries for the settings app.

Hyprland updates change plugin internals. When you update Hyprland, rebuild the plugin from [gravesxe/hyprcursorblur](https://github.com/gravesxe/hyprcursorblur) with the matching headers.

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="install"></a>
<div align="center"><img src="docs/title-install.svg" alt="Install"/></div>

Download the latest `cursorblur-v0.1.1-linux-x86_64.tar.gz` from [Releases](https://github.com/rainmuststay/cursorblur/releases/latest), then:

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

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="settings"></a>
<div align="center"><img src="docs/title-settings.svg" alt="Settings"/></div>

| Setting | Default | Range | Meaning |
|---|---|---|---|
| Enabled | on | on/off | Draw the blur |
| Opacity | 50% | 1–100 | How solid the blur is behind the pointer |
| Trail length | 25 ms | 10–150 | How far back in time the blur reaches |
| Minimum speed | 29 cm/s | 0–100 | No blur below this speed; 0 = always blur |
| Pause in fullscreen | on | on/off | No blur on a monitor showing a fullscreen window |

The app reads live values from `hyprctl getoption`, applies changes immediately with `hyprctl eval`, and saves them into the managed block in your config. **Reset defaults** restores the values above.

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="uninstall"></a>
<div align="center"><img src="docs/title-uninstall.svg" alt="Uninstall"/></div>

From the extracted bundle (or the repository checkout):

```sh
./uninstall.sh
```

This removes the installed files and the config block. Log out or unload the plugin to remove it from the running compositor.

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="build"></a>
<div align="center"><img src="docs/title-build.svg" alt="Build"/></div>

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

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="credits"></a>
<div align="center"><img src="docs/title-credits.svg" alt="Credits"/></div>

- Windows original: sidlikesgrapess - [CursorMotionBlur](https://github.com/sidlikesgrapess/CursorMotionBlur)
- Hyprland plugin: gravesxe - [hyprcursorblur](https://github.com/gravesxe/hyprcursorblur)
- Settings app and packaging: rainmuststay

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<a name="license"></a>
<div align="center"><img src="docs/title-license.svg" alt="License"/></div>

Public domain ([Unlicense](LICENSE)).

<div align="center"><img src="docs/divider.svg" width="100%" alt=""/></div>

<div align="center"><img src="docs/footer.svg" width="100%" alt="Give your cursor a trail that fades as you move."/></div>
