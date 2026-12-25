#!/usr/bin/env bash
# shellcheck disable=SC2034

iso_name="lubarchy"
iso_label="LUBARCHY_$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m)"
iso_publisher="Lubarchy Project <https://github.com/lubarchy/lubarchyos>"
iso_application="Lubarchy OS Live/Install Medium"
iso_version="$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y.%m.%d)"
install_dir="lubarchy"
buildmodes=('iso')
bootmodes=('bios.syslinux' 'uefi.systemd-boot')
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '15' '-b' '1M')
bootstrap_tarball_compression=('zstd' '-c' '-T0' '--auto-threads=logical' '--long' '-19')
file_permissions=(
  ["/etc/sudoers.d/wheel"]="0:0:440"
  ["/root"]="0:0:750"
  ["/usr/local/bin/lubarchy-gpu-detect.sh"]="0:0:755"
  ["/usr/local/bin/lubarchy-install"]="0:0:755"
  ["/usr/local/bin/lubarchy-welcome"]="0:0:755"
  ["/usr/local/bin/lubarchy-update"]="0:0:755"
  ["/usr/local/bin/lubarchy-limine-sync"]="0:0:755"
  ["/usr/local/bin/lubarchy-session"]="0:0:755"
  ["/usr/local/bin/lubarchy-theme-set"]="0:0:755"
  ["/usr/local/bin/lubarchy-live-selftest"]="0:0:755"
  ["/usr/local/bin/lubarchy-launch-tui"]="0:0:755"
  ["/usr/local/bin/lubarchy-webapp"]="0:0:755"
  ["/usr/local/bin/lubarchy"]="0:0:755"
  ["/usr/local/bin/lubarchy-new"]="0:0:755"
  ["/usr/local/bin/hexstrike"]="0:0:755"
  ["/usr/local/bin/rea"]="0:0:755"
)
