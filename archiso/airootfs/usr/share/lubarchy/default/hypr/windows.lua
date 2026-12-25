-- Window rules and transparency parity for Lubarchy OS.

L.window(".*", { suppress_event = "maximize" })

-- Prevent empty XWayland helper windows from stealing focus.
L.window(
  {
    class = "^$",
    title = "^$",
    xwayland = true,
    float = true,
    fullscreen = false,
    pin = false,
  },
  { no_focus = true }
)

-- Tag terminals uniformly for clipboard and transparency rules.
L.window(
  "(Alacritty|kitty|com.mitchellh.ghostty|foot|org\\.codeberg\\.dnkl\\.foot|wezterm|org\\.lubarchy\\..*|TUI\\..*)",
  { tag = "+terminal" }
)

-- Floating utility windows.
L.window("org.lubarchy.welcome", { float = true, center = true, size = "880 600" })
L.window("org.gnome.Calculator", { float = true })
L.window("satty", { float = true })
L.window("imv", { float = true })

-- Standard transparency opt-ins.
L.transparent_window({ tag = "terminal" })
L.transparent_window("(org\\.gnome\\.Nautilus)")
L.transparent_window({ tag = "transparent" })
