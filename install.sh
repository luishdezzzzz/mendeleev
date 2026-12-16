#!/usr/bin/env bash
# Instalador para Arch Linux (y derivadas). Uso:
#   ./install.sh              instala en /usr/local/bin
#   PREFIX=/usr ./install.sh  instala en /usr/bin
#   ./install.sh --user       instala en ~/.local/bin (sin sudo para copiar)
#   ./install.sh --uninstall  desinstala
set -euo pipefail

PREFIX="${PREFIX:-/usr/local}"
MODE="system"
case "${1:-}" in
  --user) MODE="user"; PREFIX="$HOME/.local" ;;
  --uninstall) MODE="uninstall" ;;
  "") ;;
  *) echo "Opción desconocida: $1" >&2; exit 1 ;;
esac

SUDO=""
[[ "$MODE" != "user" && $EUID -ne 0 ]] && SUDO="sudo"

if [[ "$MODE" == "uninstall" ]]; then
  $SUDO rm -fv "$PREFIX/bin/mendeleev"
  rm -fv "$HOME/.local/bin/mendeleev"
  echo "Mendeleev desinstalado."
  exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
  if command -v pacman >/dev/null 2>&1; then
    echo "==> Instalando Rust y herramientas de compilación con pacman…"
    sudo pacman -S --needed --noconfirm rust base-devel
  else
    echo "Falta cargo. Instala Rust (https://rustup.rs) y vuelve a ejecutar." >&2
    exit 1
  fi
fi

echo "==> Compilando (release)…"
cargo build --release --locked

echo "==> Instalando en $PREFIX/bin …"
$SUDO install -Dm755 target/release/mendeleev "$PREFIX/bin/mendeleev"

echo
echo "Listo. Ejecuta: mendeleev"
if [[ "$MODE" == "user" ]] && [[ ":$PATH:" != *":$HOME/.local/bin:"* ]]; then
  echo "Aviso: añade ~/.local/bin a tu PATH (p. ej. en ~/.bashrc o ~/.zshrc):"
  echo '  export PATH="$HOME/.local/bin:$PATH"'
fi
