-- Lubarchy OS autostart
hl.on("hyprland.start", function()
  hl.exec_cmd("dbus-update-activation-environment --systemd --all")
  hl.exec_cmd("mako")
  hl.exec_cmd("/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1")
  hl.exec_cmd("quickshell -p /usr/share/lubarchy/shell")
  hl.exec_cmd("lubarchy-live-selftest")
end)
