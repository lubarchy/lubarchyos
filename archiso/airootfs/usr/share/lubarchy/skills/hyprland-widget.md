# Hyprland 0.57 Lua Configuration Guide

Lubarchy OS configures **Hyprland 0.57** using its **native Lua runtime**, not legacy `hyprland.conf` files. Do not create or edit `.conf` files for Hyprland rules, keybindings, monitors, or styling.

## Architecture & Load Order

The entrypoint at `~/.config/hypr/hyprland.lua` runs in four phases:

1. **Bootstrap** (`/usr/share/lubarchy/default/hypr/bootstrap.lua`, or `$LUBARCHY_PATH/default/hypr/bootstrap.lua`):
   - Clears cached Lua modules under `default.hypr`, `hypr`, and `lubarchy.themes.active` from `package.loaded` so reloads pick up changes cleanly.
   - Prepends `~/.config/?.lua`, `~/.config/lubarchy/themes/active/?.lua`, and `$LUBARCHY_PATH/?.lua` to `package.path`.
2. **System defaults & active theme** (`require("default.hypr.lubarchy")`):
   - Loads `default.hypr.helpers`, `monitors`, `input`, `looknfeel`, `bindings`, `windows`, and `autostart` in order.
   - Executes `~/.config/lubarchy/themes/active/hyprland.lua` via `pcall(dofile, ...)` if present.
3. **User module overrides** (`~/.config/hypr/*.lua`):
   - Optionally loads `hypr.monitors`, `hypr.input`, `hypr.bindings`, `hypr.looknfeel`, and `hypr.autostart` via `L.require_optional(...)`.
4. **Modular drop-in overrides** (`~/.config/lubarchy/overrides/hypr/*.lua`):
   - Runs `L.load_overrides()`, executing matching `.lua` files in lexicographical (`sort`) order via `pcall(dofile, file)`.

## Strict Layer Separation

| Path | Ownership | Policy |
| --- | --- | --- |
| `/usr/share/lubarchy/default/hypr/*.lua` | System package | **Read-only.** Never edit directly; updates overwrite this directory. |
| `~/.config/lubarchy/themes/active/hyprland.lua` | Theme generator | Managed by `lubarchy-theme-set`. Do not hand-edit. |
| `~/.config/hypr/hyprland.lua` | User entrypoint | Keep intact so bootstrap, defaults, and overrides load in order. |
| `~/.config/hypr/{monitors,input,bindings,looknfeel,autostart}.lua` | User module overrides | Optional per-domain files loaded with `L.require_optional(...)`. |
| `~/.config/lubarchy/overrides/hypr/*.lua` | Modular drop-ins | **Preferred place** for custom bindings, rules, and widget tweaks. Prefix with numbers (e.g. `20-custom.lua`) to control load order. |

> **Tip:** Because `L.load_overrides()` wraps each file in `pcall(dofile, file)`, a broken override fails silently instead of blocking startup. Always syntax-check before reloading.

## Core Hyprland Lua APIs (`hl.*`)

Use the native `hl` API for compositor settings, events, and dispatchers:

- `hl.config({ ... })` — Apply nested compositor tables (`input`, `general`, `decoration`, `animations`, `misc`, `dwindle`).
  ```lua
  hl.config({
    input = { kb_layout = "us", touchpad = { natural_scroll = true, tap_to_click = true } },
    general = { gaps_in = 5, gaps_out = 10, border_size = 2, layout = "dwindle" },
    decoration = { rounding = 8, shadow = { enabled = false }, blur = { enabled = false } },
  })
  ```
- `hl.monitor({ output, mode, position, scale })` — Define display layout (default fallback uses `output = ""`, `mode = "preferred"`, `position = "auto"`, `scale = "auto"`).
- `hl.env(name, value)` — Export session environment variables (e.g. `hl.env("XCURSOR_SIZE", "24")`).
- `hl.on("hyprland.start", fn)` — Register a startup callback. Inside `fn`, launch processes with `hl.exec_cmd("cmd")`.
- `hl.dsp.*` — Construct dispatchers passed to bindings:
  - `hl.dsp.exec_cmd("command")`
  - `hl.dsp.window.close()`
  - `hl.dsp.window.float({ action = "toggle" })`
  - `hl.dsp.window.fullscreen({ mode = "fullscreen" })` (or `mode = "maximized"`)
  - `hl.dsp.window.move({ workspace = "2" })` (or `{ workspace = "special:scratchpad", follow = false }`)
  - `hl.dsp.layout("togglesplit")`
  - `hl.dsp.focus({ direction = "l" | "r" | "u" | "d" })` or `hl.dsp.focus({ workspace = "1" })`
  - `hl.dsp.workspace.toggle_special("scratchpad")`

## Lubarchy Helpers (`L.*`)

Defined in `/usr/share/lubarchy/default/hypr/helpers.lua` and loaded before user overrides:

- `L.bind(keys, description, dispatcher, opts)` — Attaches `opts.description = description`. If `dispatcher` is a string, wraps it with `hl.dsp.exec_cmd(dispatcher)`. Calls `hl.bind(keys, dispatcher, options)`.
- `L.window(match, rules)` — Builds a window rule spec from `rules`. If `match` is a string, sets `spec.match.class = match`; if `match` is a table (e.g. `{ class = "^$", title = "^$", xwayland = true }`), copies keys into `spec.match`. Calls `hl.window_rule(spec)`.
- `L.exec_on_start(command)` — Shorthand for `hl.on("hyprland.start", function() hl.exec_cmd(command) end)`.
- `L.require_optional(mod)` — Runs `pcall(require, mod)` and returns the module table or `nil` when missing.
- `L.load_overrides()` — Discovers `~/.config/lubarchy/overrides/hypr/*.lua`, sorts paths lexicographically, and executes each with `pcall(dofile, file)`.

### Existing Default Bindings to Avoid Colliding With

`SUPER + Return` (`ghostty`), `SUPER + Space` (`fuzzel`), `SUPER + E` (`nautilus`), `SUPER + C` (`gnome-calculator`), `SUPER + SHIFT + T` (cycle theme), `SUPER + W` / `SUPER + Q` (close), `SUPER + J` (toggle split), `SUPER + T` (toggle float), `SUPER + F` / `SUPER + ALT + F` (fullscreen / maximize), `SUPER + Arrows` (focus), `SUPER + 1..9` / `SUPER + SHIFT + 1..9` (workspaces), `SUPER + S` / `SUPER + SHIFT + S` (scratchpad).

## Ready-to-Use Override Example

Create `~/.config/lubarchy/overrides/hypr/20-custom.lua`:

```lua
-- ~/.config/lubarchy/overrides/hypr/20-custom.lua
-- Custom keybindings and floating window rules (loaded after system defaults).

-- Launch a floating system monitor widget with SUPER + ALT + M
L.bind("SUPER + ALT + M", "Open system monitor", "ghostty --class=lubarchy-sysmon -e btop")

-- Bind a Hyprland dispatcher directly
L.bind("SUPER + SHIFT + F", "Toggle floating", hl.dsp.window.float({ action = "toggle" }))

-- Float and match by class regex string
L.window("lubarchy-sysmon", { float = true })

-- Match multiple attributes with a table
L.window({ class = "org\\.gnome\\.Calculator", float = true }, { no_focus = false })
```

To also tweak compositor options or start a daemon from the same override file:

```lua
hl.config({
  general = {
    gaps_out = 12,
  },
})

L.exec_on_start("way-displays")
```

## Safe Validation & Live Reload Workflow

Always validate Lua syntax before reloading the running compositor:

```bash
# 1. Syntax-check the edited file (exits non-zero on error, writes no bytecode)
luac -p ~/.config/lubarchy/overrides/hypr/20-custom.lua

# 2. Syntax-check all drop-in overrides at once
for f in ~/.config/lubarchy/overrides/hypr/*.lua; do
  luac -p "$f" || exit 1
done

# 3. Reload Hyprland directly
hyprctl reload

# 4. Or reload via the Lubarchy CLI (returns JSON with hyprland & quickshell status)
lubarchy wm reload
```

If a drop-in appears to have no effect after `hyprctl reload`:

1. Confirm the filename ends in `.lua` under `~/.config/lubarchy/overrides/hypr/`.
2. Re-run `luac -p <file>.lua` — syntax errors are silently swallowed by `pcall(dofile, file)`.
3. Check load order: a higher-numbered file (e.g. `90-local.lua`) runs after `20-custom.lua`.
4. To test a runtime error in isolation, run `lua` or check Hyprland logs after verifying the override does not depend on missing globals.
