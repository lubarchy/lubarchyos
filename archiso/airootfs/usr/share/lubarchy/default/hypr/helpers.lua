-- Shared Lua helpers for Lubarchy OS Hyprland configuration.

L = L or {}

function L.require_optional(mod)
  local ok, result = pcall(require, mod)
  if ok then
    return result
  end
  return nil
end

function L.cmd_present(command)
  if command:find("/", 1, true) then
    local f = io.open(command, "r")
    if f then
      f:close()
      return true
    end
    return false
  end
  local path = os.getenv("PATH") or "/usr/local/bin:/usr/bin"
  for dir in (path .. ":"):gmatch("([^:]*):") do
    local candidate = (dir ~= "" and dir or ".") .. "/" .. command
    local f = io.open(candidate, "r")
    if f then
      f:close()
      return true
    end
  end
  return false
end

function L.bind(keys, description, dispatcher, opts)
  local options = {}
  for k, v in pairs(opts or {}) do
    options[k] = v
  end
  if description then
    options.description = description
  end
  if type(dispatcher) == "string" then
    dispatcher = hl.dsp.exec_cmd(dispatcher)
  end
  hl.bind(keys, dispatcher, options)
end

function L.exec_on_start(command)
  hl.on("hyprland.start", function()
    hl.exec_cmd(command)
  end)
end

function L.window(match, rules)
  local spec = {}
  for k, v in pairs(rules or {}) do
    spec[k] = v
  end
  spec.match = spec.match or {}
  if type(match) == "string" then
    spec.match.class = match
  else
    for k, v in pairs(match) do
      spec.match[k] = v
    end
  end
  hl.window_rule(spec)
end

function L.transparent_window(match, opacity)
  L.window(match, { opacity = opacity or "0.97 0.92" })
end

local function send_shortcut_once(mods, key)
  return function()
    hl.dispatch(hl.dsp.send_key_state({ mods = mods, key = key, state = "down" }))
    hl.timer(function()
      hl.dispatch(hl.dsp.send_key_state({ mods = mods, key = key, state = "up" }))
    end, { timeout = 50, type = "oneshot" })
  end
end

local function active_window_is_terminal()
  local window = hl.get_active_window()
  if not window then
    return false
  end
  for _, tag in ipairs(window.tags or {}) do
    if tag:gsub("%*$", "") == "terminal" then
      return true
    end
  end
  return false
end

L.send_shortcut_once = send_shortcut_once

function L.universal_clipboard(default_mods, default_key, terminal_mods, terminal_key)
  return function()
    if active_window_is_terminal() then
      send_shortcut_once(terminal_mods, terminal_key)()
    else
      send_shortcut_once(default_mods, default_key)()
    end
  end
end

function L.load_overrides()
  local home = os.getenv("HOME") or ""
  local dir = home .. "/.config/lubarchy/overrides/hypr"
  local pipe = io.popen("ls -1 '" .. dir .. "'/*.lua 2>/dev/null | sort")
  if not pipe then
    return
  end
  for file in pipe:lines() do
    pcall(dofile, file)
  end
  pipe:close()
end
