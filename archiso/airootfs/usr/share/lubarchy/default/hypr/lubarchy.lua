-- Lubarchy OS Hyprland master entrypoint (loads defaults, active theme, and user overrides)
require("default.hypr.helpers")
require("default.hypr.envs")
require("default.hypr.monitors")
require("default.hypr.input")
require("default.hypr.looknfeel")
require("default.hypr.bindings")
require("default.hypr.windows")
require("default.hypr.autostart")

local home = os.getenv("HOME") or ""
local active_theme = home .. "/.config/lubarchy/themes/active/hyprland.lua"
local f = io.open(active_theme, "r")
if f then
  f:close()
  pcall(dofile, active_theme)
end
