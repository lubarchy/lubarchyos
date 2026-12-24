-- Lubarchy OS user Hyprland entrypoint
dofile((os.getenv("LUBARCHY_PATH") or "/usr/share/lubarchy") .. "/default/hypr/bootstrap.lua")

require("default.hypr.lubarchy")

-- User-level overrides loaded after system defaults
L.require_optional("hypr.monitors")
L.require_optional("hypr.input")
L.require_optional("hypr.bindings")
L.require_optional("hypr.looknfeel")
L.require_optional("hypr.autostart")

-- Modular drop-in overrides under ~/.config/lubarchy/overrides/hypr/*.lua
L.load_overrides()
