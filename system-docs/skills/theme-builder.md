# Theme Builder Guide

Single-source-of-truth operational reference for authoring, validating, applying, and verifying Lubarchy OS themes.

## 1. Theme Locations

| Path | Access | Purpose |
| --- | --- | --- |
| `/usr/share/lubarchy/themes/<name>/` | Read-only (OS image) | Built-in system themes (e.g. `midnight`, `tokyo-night`, `nord`). |
| `~/.config/lubarchy/themes/<name>/` | Writable (user) | Custom themes and local overrides of system themes. Never overwritten by OS updates. |
| `~/.config/lubarchy/themes/active/` | Generated (runtime) | Materialized assets for the active theme. Never edit directly; `active` is a reserved name. |

**Lookup precedence:** `~/.config/lubarchy/themes/<name>/theme.json` overrides `/usr/share/lubarchy/themes/<name>/theme.json`.

## 2. Theme Contract (`theme.schema.json`)

Schema: `/usr/share/lubarchy/schemas/theme.schema.json` (JSON Schema Draft 2020-12, `additionalProperties: false` at both root and `colors`).

### Root keys (all required)

| Key | Type | Constraint |
| --- | --- | --- |
| `name` | `string` | Matches `^[a-z0-9][a-z0-9._-]{0,63}$`; cannot be `"active"`. |
| `mode` | `string` | `"dark"` or `"light"` (drives desktop/GTK color-scheme polarity). |
| `colors` | `object` | Contains the 5 required keys below plus up to 8 optional keys. |

### `colors` keys (13 total, all `#RRGGBB` matching `^#[0-9a-fA-F]{6}$`)

- **Required (5):** `background`, `surface`, `foreground`, `muted`, `accent`
- **Optional (8):** `selection`, `accent_alt`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`

Fallback behavior when optional keys are omitted:
- `lubarchy-theme-set`: `selection` → `surface`, `accent_alt` → `accent`, `red` → `#f7768e`.
- `lubarchy-wm`: `selection` → `#334155`, `accent_alt` → `accent`, `red` → `#f87171`.

### Reference example (`midnight`)

`theme.json`:

```json
{
  "name": "midnight",
  "mode": "dark",
  "colors": {
    "background": "#0f172a",
    "surface": "#1e293b",
    "foreground": "#e2e8f0",
    "muted": "#475569",
    "selection": "#334155",
    "accent": "#38bdf8",
    "accent_alt": "#818cf8",
    "red": "#f87171",
    "green": "#4ade80",
    "yellow": "#facc15",
    "blue": "#38bdf8",
    "magenta": "#c084fc",
    "cyan": "#22d3ee"
  }
}
```

### Companion `colors.toml`

Optional flat TOML mirror copied into `~/.config/lubarchy/themes/active/colors.toml` when present in the theme directory. Keep it synchronized with `theme.json`:

```toml
mode = "dark"
name = "midnight"

background = "#0f172a"
surface = "#1e293b"
foreground = "#e2e8f0"
muted = "#475569"
selection = "#334155"
accent = "#38bdf8"
accent_alt = "#818cf8"
red = "#f87171"
green = "#4ade80"
yellow = "#facc15"
blue = "#38bdf8"
magenta = "#c084fc"
cyan = "#22d3ee"
```

## 3. Generated Live Outputs

Applying a theme populates `~/.config/lubarchy/themes/active/`:

| File | Contents |
| --- | --- |
| `theme.json` | Copied source palette definition. |
| `theme.name` | Active theme identifier (single line). |
| `colors.toml` | Copied flat TOML mirror (if present in source theme directory). |
| `hyprland.lua` | Hyprland 0.57 Lua snippet calling `hl.config({ general = { col = ... }, group = { col = ... } })`. |
| `ghostty.conf` | Ghostty `background`, `foreground`, `cursor-color`, `selection-background`, `selection-foreground`. |
| `fuzzel.ini` | Fuzzel `[colors]` section (`RRGGBBAA` hex values). |
| `mako.conf` | Mako notification `background-color`, `text-color`, `border-color`, `progress-color`. |
| `gtk.css` | GTK `@define-color` tokens (`window_*`, `view_*`, `accent*`, `destructive_color`). |

### Reload side effects (when `--no-reload` / `no_reload` is not set)

`lubarchy-theme-set` performs the full desktop sync:
1. Reloads Hyprland via `hyprctl reload` (when `HYPRLAND_INSTANCE_SIGNATURE` is set).
2. Reloads Mako via `makoctl reload` (when `mako` is running).
3. Syncs GTK/desktop polarity via `gsettings set org.gnome.desktop.interface color-scheme 'prefer-light'` (`mode == "light"`) or `'prefer-dark'` (when `DBUS_SESSION_BUS_ADDRESS` is set).
4. Runs every executable file in `~/.config/lubarchy/hooks/theme-set.d/*`, passing the applied theme name as `$1`.

> Note: `lubarchy wm theme-set`, HTTP `POST /v1/wm/themes/apply`, and MCP `theme_set` write the same files atomically via `lubarchy-wm` and call Hyprland IPC reload, but do not run `makoctl`, `gsettings`, or `theme-set.d` hooks. Run `lubarchy-theme-set <name>` when full desktop sync is required.

## 4. Scaffold & Validate a New Theme

Scaffold into `~/.config/lubarchy/themes/<name>/` (`theme.json` + `colors.toml`):

```bash
lubarchy-new theme <name>
# Optional flags:
#   --output-dir <dir>   Override parent directory
#   --dry-run            Validate name and preview actions without writing files
```

Note: `lubarchy-new` accepts `[a-zA-Z0-9._-]`, rejects `..` and `active`, and defaults to `~/.config/lubarchy/themes`. Keep `<name>` lowercase to satisfy `theme.schema.json`.

Edit `theme.json` and `colors.toml` with your palette, then validate:

```bash
python3 /usr/share/lubarchy/schemas/validate.py theme ~/.config/lubarchy/themes/<name>/theme.json
```

Expected output: `OK theme: ...` (exit `0`). Non-zero exit prints the exact schema violation. Run `--self-test` to verify the validator itself.

## 5. Apply Live & Verify

### CLI (`lubarchy-theme-set`)

```bash
lubarchy-theme-set <name>              # Apply and reload desktop + hooks
lubarchy-theme-set <name> --no-reload  # Regenerate active/ files only
lubarchy-theme-set --next              # Cycle to the next theme
lubarchy-theme-set --list              # List system and user themes
lubarchy-theme-set --current           # Print active theme name
```

### CLI (`lubarchy`)

```bash
lubarchy wm themes
lubarchy wm theme-set <name>
lubarchy wm theme-set <name> --no-reload
```

### HTTP API (`lubarchy-core`)

`POST /v1/wm/themes/apply`

```json
{ "name": "<name>", "no_reload": false }
```

Response (`200 OK`):

```json
{ "active": "<name>", "reloaded": true }
```

Use `GET /v1/wm/themes` to list `{ "active": ..., "available": [...] }`.

### MCP Tool

- `theme_list` — input `{}` → active and available themes.
- `theme_set` — input `{ "name": "<name>", "no_reload": false }` (`no_reload` optional).

### Post-Apply Verification

```bash
luac -p ~/.config/lubarchy/themes/active/hyprland.lua
python3 /usr/share/lubarchy/schemas/validate.py theme ~/.config/lubarchy/themes/active/theme.json
cat ~/.config/lubarchy/themes/active/theme.name
ls -1 ~/.config/lubarchy/themes/active/
```

`luac -p` must exit `0` with no stderr output, confirming the generated Hyprland 0.57 Lua config parses cleanly.
