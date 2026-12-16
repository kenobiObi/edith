#!/usr/bin/env bash
# Installs edith and creates the `edith` command (Linux: Debian/Ubuntu/Fedora/...).
#
#   ./install.sh              install for the current user (~/.local/bin)
#   ./install.sh --system     install for everyone (/usr/local/bin, asks for sudo)
#   ./install.sh --uninstall  uninstall (add --system if installed system-wide)
#   ./install.sh --keep-build keep the build files (target/) after installing
set -euo pipefail

CMD="edith"
BIN_NAME="edith"
APP_NAME="edith"   # name shown in the applications menu
MIN_RUST="1.85"   # recent dependencies use edition 2024
SYSTEM=0
UNINSTALL=0
KEEP_BUILD=0
RUSTUP_INSTALLED_BY_US=0

for arg in "$@"; do
  case "$arg" in
    --system)    SYSTEM=1 ;;
    --uninstall) UNINSTALL=1 ;;
    --keep-build) KEEP_BUILD=1 ;;
    -h|--help)   sed -n '2,7p' "$0"; exit 0 ;;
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
if [ "$SYSTEM" -eq 1 ]; then
  MAN_DIR="/usr/local/share/man/man1"
else
  MAN_DIR="${HOME}/.local/share/man/man1"   # found by man-db because ~/.local/bin is in PATH
fi
MAN_DEST="${MAN_DIR}/${CMD}.1"

# Desktop entry + icons (freedesktop.org locations)
if [ "$SYSTEM" -eq 1 ]; then
  DATA_DIR="/usr/local/share"
else
  DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
fi
APPS_DIR="${DATA_DIR}/applications"
ICONS_DIR="${DATA_DIR}/icons/hicolor"
DESKTOP_DEST="${APPS_DIR}/${CMD}.desktop"

# Refresh the man-db index (only useful for system-wide installs; harmless otherwise)
update_mandb() {
  if [ "$SYSTEM" -eq 1 ] && command -v mandb >/dev/null 2>&1; then
    $SUDO mandb -q >/dev/null 2>&1 || true
  fi
}

# `sudo` ignores the user's PATH and only searches its own `secure_path`, so a user install
# (~/.local/bin) is invisible to it ("sudo: <cmd>: command not found").
ROOT_SUDO="sudo"
[ "$(id -u)" -eq 0 ] && ROOT_SUDO=""

# True if `sudo <cmd>` can find the command
sudo_finds_cmd() { sudo sh -c 'command -v "$1" >/dev/null 2>&1' _ "$CMD"; }

# Make `sudo <cmd>` work, with the user's consent. Creates a symlink to the installed binary.
setup_sudo_access() {
  command -v sudo >/dev/null 2>&1 || return 0
  [ -z "$ROOT_SUDO" ] && return 0   # already root: nothing to do

  if [ "$SYSTEM" -eq 1 ]; then
    # Installed in /usr/local/bin: just check that sudo's secure_path includes it
    if sudo_finds_cmd; then echo "✔ « sudo ${CMD} » fonctionne."; return 0; fi
  else
    read -r -p "  Rendre « sudo ${CMD} » utilisable (crée un lien dans /usr/local/bin, demande sudo) ? [O/n] " rep
    case "$rep" in
      n|N) echo "ℹ « sudo ${CMD} » ne trouvera pas la commande (sudo ignore ~/.local/bin). Utilise : sudo ${DEST}"; return 0 ;;
    esac
    if sudo mkdir -p /usr/local/bin && sudo ln -sf "$DEST" "/usr/local/bin/${CMD}" && sudo_finds_cmd; then
      echo "✔ « sudo ${CMD} » fonctionne (lien : /usr/local/bin/${CMD})."
      return 0
    fi
  fi

  # This sudoers does not search /usr/local/bin: fall back to /usr/bin
  echo "⚠ Le sudoers de cette machine ne cherche pas dans /usr/local/bin."
  read -r -p "  Créer un lien dans /usr/bin à la place ? [O/n] " rep
  case "$rep" in n|N) echo "ℹ Aucun lien créé. Utilise : sudo ${DEST}"; return 0 ;; esac
  if sudo ln -sf "$DEST" "/usr/bin/${CMD}" && sudo_finds_cmd; then
    echo "✔ « sudo ${CMD} » fonctionne (lien : /usr/bin/${CMD})."
  else
    echo "⚠ Impossible de rendre « sudo ${CMD} » utilisable automatiquement."
  fi
}

# Remove the symlinks created by setup_sudo_access (only links pointing to our binary)
remove_sudo_links() {
  local l target
  for l in "/usr/local/bin/${CMD}" "/usr/bin/${CMD}"; do
    [ -L "$l" ] || continue
    target="$(readlink "$l")"
    case "$target" in
      "$DEST"|"/usr/local/bin/${CMD}")
        $ROOT_SUDO rm -f "$l" && echo "✔ Lien ${l} supprimé." ;;
    esac
  done
}

# Ask the desktop environment to re-read the application and icon databases (best effort)
refresh_desktop_caches() {
  if command -v update-desktop-database >/dev/null 2>&1; then
    $SUDO update-desktop-database -q "$APPS_DIR" >/dev/null 2>&1 || true
  fi
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    $SUDO gtk-update-icon-cache -q -t -f "$ICONS_DIR" >/dev/null 2>&1 || true
  fi
}

# Install the .desktop entry (application menu) and the icons. Linux only.
install_desktop_entry() {
  local tpl="assets/edith.desktop.in" exec_path content tmp src rel sizedir count=0
  if [ ! -f "$tpl" ]; then
    echo "⚠ Modèle d'entrée de bureau introuvable (${tpl}) : pas d'icône ni d'entrée dans le menu des applications."
    return 0
  fi

  # Absolute path: desktop sessions do not always have ~/.local/bin in their PATH.
  # The Exec key needs quotes if the path contains spaces.
  exec_path="$DEST"
  case "$exec_path" in *" "*) exec_path="\"${exec_path}\"" ;; esac

  content="$(<"$tpl")"
  content="${content//@NAME@/"$APP_NAME"}"
  content="${content//@EXEC@/"$exec_path"}"
  content="${content//@CMD@/"$CMD"}"
  tmp="$(mktemp)"
  printf '%s\n' "$content" > "$tmp"
  $SUDO install -Dm644 "$tmp" "$DESKTOP_DEST"
  rm -f "$tmp"

  # Icons: assets/icons/hicolor/<size>/apps/<anything>.{png,svg}  ->  <ICONS_DIR>/<size>/apps/<cmd>.<ext>
  for src in assets/icons/hicolor/*/apps/*.*; do
    [ -f "$src" ] || continue
    rel="${src#assets/icons/hicolor/}"
    sizedir="${rel%%/*}"
    $SUDO install -Dm644 "$src" "${ICONS_DIR}/${sizedir}/apps/${CMD}.${src##*.}"
    count=$((count + 1))
  done

  refresh_desktop_caches
  echo "✔ Entrée de menu installée : ${DESKTOP_DEST}  (${count} icônes)"
}

remove_desktop_entry() {
  local removed=0 f
  if [ -e "$DESKTOP_DEST" ]; then $SUDO rm -f "$DESKTOP_DEST"; removed=1; fi
  for f in "${ICONS_DIR}"/*/apps/"${CMD}".png "${ICONS_DIR}"/*/apps/"${CMD}".svg; do
    if [ -e "$f" ]; then $SUDO rm -f "$f"; removed=1; fi
  done
  if [ "$removed" -eq 1 ]; then
    refresh_desktop_caches
    echo "✔ Entrée de menu et icônes supprimées."
  fi
  return 0
}

# ── Uninstall ──
if [ "$UNINSTALL" -eq 1 ]; then
  remove_sudo_links
  if [ -e "$DEST" ]; then
    $SUDO rm -f "$DEST"
    echo "✔ ${DEST} supprimé."
  else
    echo "Rien à supprimer : ${DEST} n'existe pas."
  fi
  if [ -e "$MAN_DEST" ]; then
    $SUDO rm -f "$MAN_DEST"
    update_mandb
    echo "✔ ${MAN_DEST} supprimé."
  fi
  remove_desktop_entry
  echo "(La configuration du thème reste dans ~/.config/edith — supprime-la à la main si tu veux.)"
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
  RUSTUP_INSTALLED_BY_US=1
  export PATH="$HOME/.cargo/bin:$PATH"
  if ! rust_ok; then
    echo "✘ Rust n'a pas pu être configuré correctement. Ouvre un nouveau terminal et relance ./install.sh"
    exit 1
  fi
fi
echo "✔ $(cargo --version)"

# ── Name clash with another "edith" (e.g. the X11 editor from x11-apps) ──
if EXISTING="$(command -v "$CMD" 2>/dev/null)" && [ "$EXISTING" != "$DEST" ]; then
  echo "⚠ Une commande « ${CMD} » existe déjà : ${EXISTING}"
  echo "  Selon l'ordre du PATH, ce sera peut-être elle qui sera lancée à la place de edith."
  read -r -p "  Continuer quand même ? [o/N] " rep
  case "$rep" in o|O|y|Y) ;; *) echo "Annulé."; exit 1 ;; esac
fi

# ── Build ──
cd "$(dirname "$0")"
echo "▶ Compilation (release)…"
cargo build --release

# ── Install ──
$SUDO mkdir -p "$DEST_DIR"
$SUDO install -m 755 "target/release/${BIN_NAME}" "$DEST"
echo "✔ Installé : ${DEST}"

# ── Manual page (must happen before the cleanup below, which may remove the sources) ──
# Look for the page in the usual places, so renaming the project or moving the file still works:
# man/<cmd>.1, <cmd>.1, man/edith.1, edith.1, then any other *.1 file.
MAN_SRC=""
for f in "man/${CMD}.1" "${CMD}.1" "man/edith.1" "edith.1" man/*.1 ./*.1; do
  if [ -f "$f" ]; then MAN_SRC="$f"; break; fi
done
MAN_INSTALLED=0
if [ -n "$MAN_SRC" ]; then
  $SUDO mkdir -p "$MAN_DIR"
  $SUDO install -m 644 "$MAN_SRC" "$MAN_DEST"
  update_mandb
  MAN_INSTALLED=1
  echo "✔ Page de manuel installée : ${MAN_DEST}  (source : ${MAN_SRC})"
else
  echo "⚠ Aucun fichier de page de manuel (*.1) trouvé dans le projet : « man ${CMD} » ne sera pas disponible."
fi

# ── Application menu entry + icons ──
install_desktop_entry

# ── sudo ──
setup_sudo_access

# ── PATH (user install only) ──
if [ "$SYSTEM" -eq 0 ]; then
  case ":${PATH}:" in
    *":${DEST_DIR}:"*) ;;
    *)
      # shellcheck disable=SC2016  # the $HOME must stay literal in the rc file
      LINE='export PATH="$HOME/.local/bin:$PATH"'
      for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
        [ -f "$rc" ] || continue
        grep -qF "$LINE" "$rc" 2>/dev/null || { printf '\n# Added by the edith installer\n%s\n' "$LINE" >> "$rc"; echo "✔ PATH mis à jour dans ${rc}"; }
      done
      echo "ℹ Ouvre un nouveau terminal (ou fais : export PATH=\"\$HOME/.local/bin:\$PATH\") pour utiliser « ${CMD} »."
      ;;
  esac
fi

# ── Cleanup: remove what is no longer needed to run the editor ──
# The installed binary is standalone, so build files and (optionally) the sources can go.
# Only things created by this script or by the build are ever removed.
SRC_DIR="$(pwd)"
REMOVE_SRC=0
if [ "$KEEP_BUILD" -eq 0 ]; then
  rm -rf "${SRC_DIR}/target"
  echo "✔ Fichiers de compilation supprimés (target/)."

  # Safety: only offer to delete the folder if it really is the edith project
  if [ "$SRC_DIR" = "/" ] || [ "$SRC_DIR" = "$HOME" ] || ! grep -q '^name = "edith"' "${SRC_DIR}/Cargo.toml" 2>/dev/null; then
    :
  elif [ -d "${SRC_DIR}/.git" ]; then
    echo "ℹ Dossier source conservé (dépôt git détecté)."
  else
    read -r -p "  Supprimer aussi le dossier source (${SRC_DIR}) ? [o/N] " rep
    case "$rep" in o|O|y|Y) REMOVE_SRC=1 ;; esac
  fi

  # Only offer to remove Rust if this very script installed it
  if [ "$RUSTUP_INSTALLED_BY_US" -eq 1 ]; then
    read -r -p "  Désinstaller aussi Rust (rustup), installé par ce script et inutile pour utiliser l'éditeur ? [o/N] " rep
    case "$rep" in
      o|O|y|Y) rustup self uninstall -y && echo "✔ Rust désinstallé." ;;
      *) echo "ℹ Rust conservé (utile pour recompiler ou pour d'autres projets)." ;;
    esac
  fi
fi

echo
if [ "$MAN_INSTALLED" -eq 1 ]; then
  echo "Terminé ! Essaie :  ${CMD} fichier.rs     (aide : man ${CMD})"
else
  echo "Terminé ! Essaie :  ${CMD} fichier.rs"
fi

# Must stay the last command: the script itself lives in the folder being removed
if [ "$REMOVE_SRC" -eq 1 ]; then
  cd "$HOME" && rm -rf "$SRC_DIR" && echo "✔ Dossier source supprimé."
fi
