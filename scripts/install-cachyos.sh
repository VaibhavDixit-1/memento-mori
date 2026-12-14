#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd -- "$script_dir/.." && pwd)"

if [[ "${EUID}" -eq 0 ]]; then
  echo "Run this script as your regular user; it calls sudo only for pacman." >&2
  exit 1
fi

if ! command -v pacman >/dev/null 2>&1 || ! command -v makepkg >/dev/null 2>&1; then
  echo "This installer requires pacman and makepkg (CachyOS/Arch Linux)." >&2
  exit 1
fi

if [[ -r /etc/os-release ]]; then
  # shellcheck disable=SC1091
  source /etc/os-release
else
  echo "Cannot identify this Linux distribution (/etc/os-release missing)." >&2
  exit 1
fi

if [[ "${ID:-}" != "cachyos" && " ${ID_LIKE:-} " != *" arch "* ]]; then
  echo "This installer targets CachyOS and Arch-based distributions; detected ${PRETTY_NAME:-unknown}." >&2
  exit 1
fi

sudo pacman -S --needed \
  base-devel \
  cmake \
  webkit2gtk-4.1 \
  curl \
  wget \
  file \
  openssl \
  appmenu-gtk-module \
  libappindicator-gtk3 \
  librsvg \
  xdotool \
  nodejs \
  pnpm \
  rustup \
  pkgconf \
  git

if ! rustup show active-toolchain >/dev/null 2>&1; then
  rustup default stable
fi

cd "$project_root"
pnpm install --frozen-lockfile
pnpm tauri build --bundles pacman

bundle_dir="$project_root/src-tauri/target/release/bundle/pacman"
if [[ ! -f "$bundle_dir/PKGBUILD" ]]; then
  echo "Tauri did not generate a PKGBUILD in $bundle_dir." >&2
  exit 1
fi

(cd "$bundle_dir" && makepkg --cleanbuild --force)

mapfile -t packages < <(find "$bundle_dir" -maxdepth 1 -type f -name 'memento-mori-bin-*.pkg.tar.zst' -print | sort)

if [[ "${#packages[@]}" -ne 1 ]]; then
  echo "Expected one pacman package in $bundle_dir; found ${#packages[@]}." >&2
  exit 1
fi

echo "Installing ${packages[0]}"
sudo pacman -U "${packages[0]}"
echo "Memento Mori is installed. Launch it from your desktop app menu or run: memento-mori"
