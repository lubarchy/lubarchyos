-- Lubarchy OS Hyprland master entrypoint
require("default.hypr.helpers")
require("default.hypr.monitors")
require("default.hypr.input")
require("default.hypr.looknfeel")
require("default.hypr.bindings")
require("default.hypr.windows")
require("default.hypr.autostart")

-- Load active generated theme overrides if present
local home = os.getenv("HOME") or ""
local active_theme = home .. "/.config/lubarchy/themes/active/hyprland.lua"
local f = io.open(active_theme, "r")
if f then
  f:close()
  pcall(dofile, active_theme)
end
