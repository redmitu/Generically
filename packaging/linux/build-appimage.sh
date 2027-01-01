#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
app_dir="${root_dir}/target/appimage/Generically.AppDir"
output="${root_dir}/target/Generically-x86_64.AppImage"

if ! command -v appimagetool >/dev/null 2>&1; then
  echo "appimagetool is required and must be available on PATH." >&2
  exit 1
fi

cd "${root_dir}"
cargo build --release --target x86_64-unknown-linux-gnu
rm -rf "${app_dir}"
mkdir -p "${app_dir}/usr/bin" "${app_dir}/usr/share/applications" \
  "${app_dir}/usr/share/icons/hicolor/scalable/apps"
install -m 0755 target/x86_64-unknown-linux-gnu/release/generically "${app_dir}/usr/bin/generically"
install -m 0644 packaging/linux/generically.desktop "${app_dir}/usr/share/applications/generically.desktop"
install -m 0644 packaging/linux/generically.svg "${app_dir}/usr/share/icons/hicolor/scalable/apps/generically.svg"
install -m 0644 packaging/linux/AppRun "${app_dir}/AppRun"
chmod 0755 "${app_dir}/AppRun"
ln -sf usr/share/applications/generically.desktop "${app_dir}/generically.desktop"
ln -sf usr/share/icons/hicolor/scalable/apps/generically.svg "${app_dir}/generically.svg"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 appimagetool "${app_dir}" "${output}"
echo "Created ${output}"
