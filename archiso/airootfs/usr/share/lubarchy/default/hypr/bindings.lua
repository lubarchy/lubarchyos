-- Keybindings matching desktop layout and upstream Lubarchy OS tools.

-- Window management
L.bind("SUPER + W", "Close window", hl.dsp.window.close())
L.bind("SUPER + Q", "Close window", hl.dsp.window.close())
L.bind("SUPER + J", "Toggle window split", hl.dsp.layout("togglesplit"))
L.bind("SUPER + T", "Toggle window floating/tiling", hl.dsp.window.float({ action = "toggle" }))
L.bind("SUPER + F", "Full screen", hl.dsp.window.fullscreen({ mode = "fullscreen" }))
L.bind("SUPER + ALT + F", "Full width", hl.dsp.window.fullscreen({ mode = "maximized" }))

-- Directional focus
L.bind("SUPER + LEFT", "Focus left window", hl.dsp.focus({ direction = "l" }))
L.bind("SUPER + RIGHT", "Focus right window", hl.dsp.focus({ direction = "r" }))
L.bind("SUPER + UP", "Focus above window", hl.dsp.focus({ direction = "u" }))
L.bind("SUPER + DOWN", "Focus below window", hl.dsp.focus({ direction = "d" }))

-- Directional swap
L.bind("SUPER + SHIFT + LEFT", "Swap window left", hl.dsp.window.swap({ direction = "l" }))
L.bind("SUPER + SHIFT + RIGHT", "Swap window right", hl.dsp.window.swap({ direction = "r" }))
L.bind("SUPER + SHIFT + UP", "Swap window up", hl.dsp.window.swap({ direction = "u" }))
L.bind("SUPER + SHIFT + DOWN", "Swap window down", hl.dsp.window.swap({ direction = "d" }))

-- Workspaces 1-10 (by keycode so bindings stay stable across layouts)
for ws = 1, 10 do
  local key = "code:" .. tostring(ws + 9)
  L.bind("SUPER + " .. key, "Switch to workspace " .. ws, hl.dsp.focus({ workspace = tostring(ws) }))
  L.bind("SUPER + SHIFT + " .. key, "Move window to workspace " .. ws, hl.dsp.window.move({ workspace = tostring(ws), follow = true }))
  L.bind("SUPER + SHIFT + ALT + " .. key, "Move window silently to workspace " .. ws, hl.dsp.window.move({ workspace = tostring(ws), follow = false }))
end

-- Scratchpad & workspace cycling
L.bind("SUPER + S", "Toggle scratchpad", hl.dsp.workspace.toggle_special("scratchpad"))
L.bind("SUPER + ALT + S", "Move window to scratchpad", hl.dsp.window.move({ workspace = "special:scratchpad", follow = false }))
L.bind("SUPER + TAB", "Next workspace", hl.dsp.focus({ workspace = "m+1" }))
L.bind("SUPER + SHIFT + TAB", "Previous workspace", hl.dsp.focus({ workspace = "m-1" }))
L.bind("SUPER + CTRL + TAB", "Former workspace", hl.dsp.focus({ workspace = "previous" }))

-- Window & monitor cycling
L.bind("ALT + SHIFT + TAB", "Lower active window", hl.dsp.window.alter_zorder({ mode = "bottom" }))
L.bind("ALT + TAB", "Next window", hl.dsp.window.cycle_next())
L.bind("ALT + SHIFT + TAB", "Previous window", hl.dsp.window.cycle_next({ next = false }))
L.bind("ALT + TAB", "Raise active window", hl.dsp.window.bring_to_top())
L.bind("CTRL + ALT + TAB", "Next monitor", hl.dsp.focus({ monitor = "+1" }))

-- Applications
L.bind("SUPER + RETURN", "Terminal", "ghostty")
L.bind("SUPER + SPACE", "App launcher", "fuzzel")
L.bind("SUPER + SHIFT + F", "File manager", "nautilus")
L.bind("SUPER + SHIFT + Q", "Calculator", "gnome-calculator")
L.bind("XF86Calculator", "Calculator", "gnome-calculator")
L.bind("SUPER + SHIFT + N", "Editor", "ghostty -e nvim")
L.bind("SUPER + ESCAPE", "Power menu", "bash -c 'choice=$(printf \"Lock\\nReboot\\nPower Off\\n\" | fuzzel --dmenu --prompt=\"System: \"); case \"$choice\" in Lock) hyprlock;; Reboot) systemctl reboot;; \"Power Off\") systemctl poweroff;; esac'")

-- Theme, bar toggle & screenshots
L.bind("SUPER + CTRL + T", "Cycle theme", "lubarchy-theme-set --next")
L.bind("SUPER + SHIFT + CTRL + SPACE", "Cycle theme", "lubarchy-theme-set --next")
L.bind("SUPER + SHIFT + SPACE", "Toggle top bar", "bash -c 'mkdir -p \"$HOME/.local/state/lubarchy/toggles\"; f=\"$HOME/.local/state/lubarchy/toggles/bar-off\"; if [ -f \"$f\" ]; then rm -f \"$f\"; else touch \"$f\"; fi'")
L.bind("PRINT", "Screenshot", "bash -c 'grim -g \"$(slurp)\" - | satty -f -'")
L.bind("SUPER + CTRL + ALT + C", "Screenshot", "bash -c 'grim -g \"$(slurp)\" - | satty -f -'")

-- Universal clipboard & clipboard history
L.bind("SUPER + A", "Select all", L.send_shortcut_once("CTRL", "A"))
L.bind("SUPER + C", "Universal copy", L.universal_clipboard("CTRL", "C", "CTRL SHIFT", "C"))
L.bind("SUPER + V", "Universal paste", L.universal_clipboard("CTRL", "V", "CTRL SHIFT", "V"))
L.bind("SUPER + X", "Universal cut", L.send_shortcut_once("CTRL", "X"))
L.bind("SUPER + CTRL + V", "Clipboard history", "bash -c 'cliphist list | fuzzel --dmenu --prompt=\"Clipboard: \" | cliphist decode | wl-copy'")

-- Audio, brightness, and media controls
L.bind("XF86AudioRaiseVolume", "Volume up", "pamixer -i 5", { locked = true, repeating = true })
L.bind("XF86AudioLowerVolume", "Volume down", "pamixer -d 5", { locked = true, repeating = true })
L.bind("ALT + XF86AudioRaiseVolume", "Volume up precise", "pamixer -i 1", { locked = true, repeating = true })
L.bind("ALT + XF86AudioLowerVolume", "Volume down precise", "pamixer -d 1", { locked = true, repeating = true })
L.bind("XF86AudioMute", "Mute", "pamixer -t", { locked = true })
L.bind("XF86AudioMicMute", "Mute microphone", "pamixer --default-source -t", { locked = true })
L.bind("XF86MonBrightnessUp", "Brightness up", "brightnessctl set +5%", { locked = true, repeating = true })
L.bind("XF86MonBrightnessDown", "Brightness down", "brightnessctl set 5%-", { locked = true, repeating = true })
L.bind("ALT + XF86MonBrightnessUp", "Brightness up precise", "brightnessctl set +1%", { locked = true, repeating = true })
L.bind("ALT + XF86MonBrightnessDown", "Brightness down precise", "brightnessctl set 1%-", { locked = true, repeating = true })
L.bind("SHIFT + XF86MonBrightnessUp", "Brightness maximum", "brightnessctl set 100%", { locked = true })
L.bind("SHIFT + XF86MonBrightnessDown", "Brightness minimum", "brightnessctl set 1%", { locked = true })
L.bind("XF86AudioNext", "Next track", "playerctl next", { locked = true })
L.bind("XF86AudioPause", "Pause", "playerctl play-pause", { locked = true })
L.bind("XF86AudioPlay", "Play", "playerctl play-pause", { locked = true })
L.bind("XF86AudioPrev", "Previous track", "playerctl previous", { locked = true })
L.bind("XF86Eject", "Eject media", "eject", { locked = true })
