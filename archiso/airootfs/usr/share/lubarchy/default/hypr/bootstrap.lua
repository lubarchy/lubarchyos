-- Lubarchy OS Hyprland Lua bootstrap

local home = os.getenv("HOME") or ""
local sys_path = os.getenv("LUBARCHY_PATH") or "/usr/share/lubarchy"
local reload_prefixes = {
  "default.hypr",
  "hypr",
  "lubarchy.themes.active",
}

local function should_reload(module)
  for _, prefix in ipairs(reload_prefixes) do
    if module == prefix or module:sub(1, #prefix + 1) == prefix .. "." then
      return true
    end
  end
  return false
end

local to_reload = {}
for module in pairs(package.loaded) do
  if should_reload(module) then
    table.insert(to_reload, module)
  end
end
for _, module in ipairs(to_reload) do
  package.loaded[module] = nil
end

package.path = home
  .. "/.config/?.lua;"
  .. home
  .. "/.config/lubarchy/themes/active/?.lua;"
  .. sys_path
  .. "/?.lua;"
  .. package.path
