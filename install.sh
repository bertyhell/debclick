#!/bin/sh
# Build, install for the current user, and make it the default handler for .deb files.
set -eu
cd "$(dirname "$0")"

cargo build --release
install -Dm755 target/release/debclick "$HOME/.local/bin/debclick"

# Use the absolute path so it works even if ~/.local/bin isn't on the desktop session's PATH.
mkdir -p "$HOME/.local/share/applications"
sed "s|^Exec=debclick|Exec=$HOME/.local/bin/debclick|" \
    debclick.desktop > "$HOME/.local/share/applications/debclick.desktop"
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true

xdg-mime default debclick.desktop application/vnd.debian.binary-package
xdg-mime default debclick.desktop application/x-deb

echo "Installed. Default .deb handler: $(xdg-mime query default application/vnd.debian.binary-package)"
