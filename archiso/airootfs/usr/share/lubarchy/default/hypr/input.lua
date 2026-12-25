-- Input and per-terminal scroll parity for Lubarchy OS.

hl.config({
  input = {
    kb_layout = "us,ara",
    kb_variant = ",",
    kb_model = "",
    kb_options = "grp:alts_toggle",
    kb_rules = "",
    follow_mouse = 1,
    sensitivity = 0,

    repeat_rate = 40,
    repeat_delay = 250,
    numlock_by_default = true,

    touchpad = {
      natural_scroll = false,
      clickfinger_behavior = true,
      scroll_factor = 0.4,
    },
  },

  misc = {
    key_press_enables_dpms = true,
    mouse_move_enables_dpms = true,
  },
})

local function terminal_scroll(class, title, factor)
  L.window(class, { scroll_touchpad = factor })
  L.window({ class = "(org\\.lubarchy\\..*|TUI\\..*)", initial_title = title }, { scroll_touchpad = factor })
end

terminal_scroll("(Alacritty|kitty)", "(Alacritty|kitty)", 1.5)
terminal_scroll("foot", "foot", 1.5)
terminal_scroll("com.mitchellh.ghostty", "Ghostty", 0.2)
