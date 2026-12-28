#!/usr/bin/env sh
# threads install script
# Usage: curl -fsSL https://raw.githubusercontent.com/Super1Windcloud/threads-tui/main/install.sh | sh
#    or: wget -qO- https://raw.githubusercontent.com/Super1Windcloud/threads-tui/main/install.sh | sh

set -e

REPO="Super1Windcloud/threads-tui"
BINARY="threads"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

# --- Detect OS and Arch ---
detect_platform() {
    OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
    ARCH="$(uname -m)"

    case "$OS" in
        linux)  OS="linux" ;;
        darwin) OS="macos" ;;
        *)
            echo "Error: Unsupported OS '$(uname -s)'"
            exit 1
            ;;
    esac

    case "$ARCH" in
        x86_64|amd64)   ARCH="amd64" ;;
        aarch64|arm64)  ARCH="arm64" ;;
        *)
            echo "Error: Unsupported architecture '$ARCH'"
            exit 1
            ;;
    esac
}

# --- Download ---
download() {
    ARTIFACT="threads-cli-${OS}-${ARCH}"
    URL="https://github.com/${REPO}/releases/latest/download/${ARTIFACT}"

    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$URL" -o "$TMPFILE"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$TMPFILE" "$URL"
    else
        echo "Error: curl or wget is required"
        exit 1
    fi
}

# --- Main ---
echo "threads installer"

detect_platform
echo "  Platform: ${OS}/${ARCH}"

TMPFILE="$(mktemp)"
trap 'rm -f "$TMPFILE"' EXIT

echo "  Downloading latest release..."
download

chmod +x "$TMPFILE"

mkdir -p "$INSTALL_DIR"
mv "$TMPFILE" "${INSTALL_DIR}/${BINARY}"

echo "  Installed to ${INSTALL_DIR}/${BINARY}"

# Check if install dir is in PATH
case ":$PATH:" in
    *":$INSTALL_DIR:"*)
        echo ""
        echo "  Done! Run '${BINARY} --help' to get started."
        ;;
    *)
        echo ""
        echo "  Add ${INSTALL_DIR} to your PATH:"
        echo "    echo 'export PATH=\"${INSTALL_DIR}:\$PATH\"' >> ~/.profile && source ~/.profile"
        ;;
esac

echo "  First time? Run '${BINARY} setup' to configure OAuth."
