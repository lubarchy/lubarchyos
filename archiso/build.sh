#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
WORK_ROOT="$REPO_ROOT/build-work"
PROFILE_DIR="$WORK_ROOT/profile"
WORK_DIR="$WORK_ROOT/work"
OUT_DIR="$REPO_ROOT/out"
MIRRORLIST="$SCRIPT_DIR/pacman.mirrorlist"

if ! command -v mkarchiso >/dev/null 2>&1; then
    echo "Error: mkarchiso not found. Install 'archiso' first." >&2
    exit 1
fi

if [[ ! -f "$MIRRORLIST" ]]; then
    echo "Error: missing $MIRRORLIST" >&2
    exit 1
fi

echo "[Lubarchy] Preparing isolated archiso build workspace in $WORK_ROOT"
# Safely unmount any stale pseudo-filesystems left behind by an aborted pacstrap
if mount | grep -qF "$WORK_DIR"; then
    while read -r mp; do
        [[ -n "$mp" ]] && sudo umount -l "$mp"
    done < <(mount | grep -F "$WORK_DIR" | awk '{print $3}' | sort -r)
fi
if mount | grep -qF "$WORK_DIR"; then
    echo "Error: active mount still present under $WORK_DIR; aborting cleanup." >&2
    exit 1
fi
sudo rm --one-file-system -rf "$PROFILE_DIR" "$WORK_DIR"
mkdir -p "$PROFILE_DIR" "$WORK_DIR" "$OUT_DIR"

cp -a "$SCRIPT_DIR"/. "$PROFILE_DIR"/

cat <<EOF > "$PROFILE_DIR/pacman.conf"
[options]
HoldPkg = pacman glibc
Architecture = auto
CheckSpace
ParallelDownloads = 4
DisableDownloadTimeout
SigLevel = Required DatabaseOptional
LocalFileSigLevel = Optional

[core]
Include = $MIRRORLIST

[extra]
Include = $MIRRORLIST

[multilib]
Include = $MIRRORLIST
EOF

chmod +x "$PROFILE_DIR"/airootfs/usr/local/bin/* 2>/dev/null || true

# Stage compiled lubarchy release binary into the ISO profile without committing it to git
LUBARCHY_BIN="$REPO_ROOT/core/target/release/lubarchy"
if [[ ! -x "$LUBARCHY_BIN" ]]; then
    echo "[Lubarchy] Building core release binary..."
    cargo build --release --manifest-path "$REPO_ROOT/core/Cargo.toml"
fi
install -m 0755 "$LUBARCHY_BIN" "$PROFILE_DIR/airootfs/usr/local/bin/lubarchy"

echo "[Lubarchy] Building ISO with official Arch mirrors into $OUT_DIR"
sudo mkarchiso -v -w "$WORK_DIR" -o "$OUT_DIR" "$PROFILE_DIR"

echo "[Lubarchy] Build complete:"
ls -lh "$OUT_DIR"/lubarchy-*.iso
