-- Lubarchy OS default keybindings (upstream apps: ghostty, nautilus, fuzzel, etc.)

-- Core applications
L.bind("SUPER + Return", "Open terminal", "ghostty")
L.bind("SUPER + Space", "Open launcher", "fuzzel")
L.bind("SUPER + E", "Open file manager", "nautilus")
L.bind("SUPER + C", "Open calculator", "gnome-calculator")
L.bind("SUPER + SHIFT + T", "Cycle theme", "lubarchy-theme-set --next")

-- Screenshots (grim + slurp + satty)
L.bind("Print", "Screenshot region", "bash -c 'grim -g \"$(slurp)\" - | satty -f -'")
L.bind("SHIFT + Print", "Screenshot full screen", "bash -c 'grim - | satty -f -'")

-- Window management
L.bind("SUPER + W", "Close window", hl.dsp.window.close())
L.bind("SUPER + Q", "Close window", hl.dsp.window.close())
L.bind("SUPER + J", "Toggle split", hl.dsp.layout("togglesplit"))
L.bind("SUPER + T", "Toggle floating", hl.dsp.window.float({ action = "toggle" }))
L.bind("SUPER + F", "Toggle fullscreen", hl.dsp.window.fullscreen({ mode = "fullscreen" }))
L.bind("SUPER + ALT + F", "Toggle maximized", hl.dsp.window.fullscreen({ mode = "maximized" }))

-- Focus
L.bind("SUPER + LEFT", "Focus left", hl.dsp.focus({ direction = "l" }))
L.bind("SUPER + RIGHT", "Focus right", hl.dsp.focus({ direction = "r" }))
L.bind("SUPER + UP", "Focus up", hl.dsp.focus({ direction = "u" }))
L.bind("SUPER + DOWN", "Focus down", hl.dsp.focus({ direction = "d" }))

-- Workspaces 1..9
for ws = 1, 9 do
  L.bind("SUPER + " .. ws, "Switch to workspace " .. ws, hl.dsp.focus({ workspace = tostring(ws) }))
  L.bind("SUPER + SHIFT + " .. ws, "Move window to workspace " .. ws, hl.dsp.window.move({ workspace = tostring(ws) }))
end

-- Scratchpad
L.bind("SUPER + S", "Toggle scratchpad", hl.dsp.workspace.toggle_special("scratchpad"))
L.bind("SUPER + SHIFT + S", "Send to scratchpad", hl.dsp.window.move({ workspace = "special:scratchpad", follow = false }))

-- Audio & brightness
L.bind("XF86AudioRaiseVolume", "Volume up", "pamixer -i 5")
L.bind("XF86AudioLowerVolume", "Volume down", "pamixer -d 5")
L.bind("XF86AudioMute", "Volume mute", "pamixer -t")
L.bind("XF86MonBrightnessUp", "Brightness up", "brightnessctl set +5%")
L.bind("XF86MonBrightnessDown", "Brightness down", "brightnessctl set 5%-")
L.bind("XF86AudioPlay", "Play/pause", "playerctl play-pause")
