#!/usr/bin/env bash
# Installs MarvEdit and creates the `edith` command (Linux: Debian/Ubuntu/Fedora/...).
#
#   ./install.sh              install for the current user (~/.local/bin)
#   ./install.sh --system     install for everyone (/usr/local/bin, asks for sudo)
#   ./install.sh --uninstall  uninstall (add --system if installed system-wide)
set -euo pipefail

CMD="edith"
BIN_NAME="marvedit"
MIN_RUST="1.85"   # recent dependencies use edition 2024
SYSTEM=0
UNINSTALL=0

for arg in "$@"; do
  case "$arg" in
    --system)    SYSTEM=1 ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help)   sed -n '2,6p' "$0"; exit 0 ;;
    *) echo "Option inconnue : $arg"; exit 1 ;;
  esac
done

if [ "$SYSTEM" -eq 1 ]; then
  DEST_DIR="/usr/local/bin"
  SUDO="sudo"
  [ "$(id -u)" -eq 0 ] && SUDO=""
else
  DEST_DIR="${HOME}/.local/bin"
  SUDO=""
fi
DEST="${DEST_DIR}/${CMD}"

# ── Uninstall ──
if [ "$UNINSTALL" -eq 1 ]; then
  if [ -e "$DEST" ]; then
    $SUDO rm -f "$DEST"
    echo "✔ ${DEST} supprimé."
  else
    echo "Rien à supprimer : ${DEST} n'existe pas."
  fi
  echo "(La configuration du thème reste dans ~/.config/marvedit — supprime-la à la main si tu veux.)"
  exit 0
fi

# ── Rust toolchain check ──
# Returns 0 if "$1" >= "$2" (version strings like 1.85.0)
version_ge() { [ "$(printf '%s\n%s\n' "$2" "$1" | sort -V | head -n1)" = "$2" ]; }

# Use rustup's toolchain first if it exists (the distro's cargo is often too old)
[ -d "$HOME/.cargo/bin" ] && export PATH="$HOME/.cargo/bin:$PATH"

rust_ok() {
  command -v cargo >/dev/null 2>&1 || return 1
  local v
  v="$(cargo --version | awk '{print $2}')"
  version_ge "$v" "$MIN_RUST"
}

if ! rust_ok; then
  if command -v cargo >/dev/null 2>&1; then
    echo "⚠ Ton Cargo est trop ancien : $(cargo --version)  (version minimale : ${MIN_RUST})."
    echo "  Le Cargo des dépôts Debian/Ubuntu est souvent périmé (erreur « feature edition2024 is required »)."
  else
    echo "✘ Rust (cargo) est introuvable."
  fi
  echo "  Il faut installer Rust avec rustup (installation dans ton dossier personnel, sans sudo)."
  read -r -p "  Installer rustup maintenant ? [O/n] " rep
  case "$rep" in
    n|N) echo "Annulé. Installe Rust à la main : https://rustup.rs"; exit 1 ;;
  esac
  if ! command -v curl >/dev/null 2>&1; then
    echo "✘ curl est requis pour installer rustup (sudo apt install curl  /  sudo dnf install curl)."
    exit 1
  fi
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  export PATH="$HOME/.cargo/bin:$PATH"
  if ! rust_ok; then
    echo "✘ Rust n'a pas pu être configuré correctement. Ouvre un nouveau terminal et relance ./install.sh"
    exit 1
  fi
fi
echo "✔ $(cargo --version)"

# ── Name clash with another "xedit" (e.g. the X11 editor from x11-apps) ──
if EXISTING="$(command -v "$CMD" 2>/dev/null)" && [ "$EXISTING" != "$DEST" ]; then
  echo "⚠ Une commande « ${CMD} » existe déjà : ${EXISTING}"
  echo "  Selon l'ordre du PATH, ce sera peut-être elle qui sera lancée à la place de MarvEdit."
  read -r -p "  Continuer quand même ? [o/N] " rep
  case "$rep" in o|O|y|Y) ;; *) echo "Annulé."; exit 1 ;; esac
fi

# A C compiler/linker is required to build Rust crates
if ! command -v cc >/dev/null 2>&1; then
    echo "C compiler not found, installing build tools (sudo required)..."
    if command -v apt-get >/dev/null 2>&1; then
        sudo apt-get update && sudo apt-get install -y build-essential pkg-config
    elif command -v dnf >/dev/null 2>&1; then
        sudo dnf install -y gcc pkgconf-pkg-config
    elif command -v pacman >/dev/null 2>&1; then
        sudo pacman -S --needed --noconfirm base-devel
    else
        echo "Unsupported distribution: please install gcc manually." >&2
        exit 1
    fi
fi

# ── Build ──
cd "$(dirname "$0")"
echo "▶ Compilation (release)…"
cargo build --release

# ── Install ──
$SUDO mkdir -p "$DEST_DIR"
$SUDO install -m 755 "target/release/${BIN_NAME}" "$DEST"
echo "✔ Installé : ${DEST}"

# ── PATH (user install only) ──
if [ "$SYSTEM" -eq 0 ]; then
  case ":${PATH}:" in
    *":${DEST_DIR}:"*) ;;
    *)
      LINE='export PATH="$HOME/.local/bin:$PATH"'
      for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
        [ -f "$rc" ] || continue
        grep -qF "$LINE" "$rc" 2>/dev/null || { printf '\n# Added by the MarvEdit installer\n%s\n' "$LINE" >> "$rc"; echo "✔ PATH mis à jour dans ${rc}"; }
      done
      echo "ℹ Ouvre un nouveau terminal (ou fais : export PATH=\"\$HOME/.local/bin:\$PATH\") pour utiliser « ${CMD} »."
      ;;
  esac
fi

echo
echo "Terminé ! Essaie :  ${CMD} fichier.rs"
