-- Shared Lua helpers for Lubarchy OS Hyprland configuration

L = L or {}

function L.require_optional(mod)
  local ok, result = pcall(require, mod)
  if ok then
    return result
  end
  return nil
end

function L.bind(keys, description, dispatcher, opts)
  local options = opts or {}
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
