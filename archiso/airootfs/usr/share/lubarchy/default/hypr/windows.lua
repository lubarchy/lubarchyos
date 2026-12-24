-- Lubarchy OS default window rules
L.window(".*", { suppress_event = "maximize" })
L.window("org\\.gnome\\.Calculator", { float = true })
L.window("imv", { float = true })
L.window("mpv", { float = true })
L.window({ class = "^$", title = "^$", xwayland = true, float = true, fullscreen = false, pin = false }, { no_focus = true })
