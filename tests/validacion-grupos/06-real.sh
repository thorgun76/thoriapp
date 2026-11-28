#!/usr/bin/env bash
# 02-real.sh / 06-real.sh — ejecutan los scripts de C.3 con el HOME **REAL**.
#
# POR QUÉ HACE FALTA
#   `02-comprobar-integridad.sh` y `06-vigilar-escrituras.sh` derivan las tres carpetas
#   reales de `$HOME`:
#
#       CONFIG_REAL="$HOME/.config/thoriapp"
#       CACHE_REAL="$HOME/.cache/thoriapp"
#       DATA_REAL="$HOME/.local/share/com.thoriapp.optimizer"
#
#   Pero esta validación **redirige HOME** al entorno aislado (00-extender-c3.sh), para que
#   `steam_roots()` no vea la biblioteca real. Con el HOME redirigido, esos dos scripts
#   vigilarían y fotografiarían el árbol **aislado**: siempre «idéntico», siempre «sin
#   escrituras». La comprobación pasaría siempre y no significaría nada.
#
#   Como los scripts de C.3 no aceptan un override, este envoltorio les pasa el HOME real
#   como variable de entorno **solo para esa invocación** y deja el resto del entorno
#   aislado intacto (XDG_*, TMPDIR y THORIAPP_C3_ENTORNO siguen apuntando al entorno).
#
# Uso:
#   ./02-real.sh antes
#   ./02-real.sh despues
#   ./06-real.sh --prueba
#   ./06-real.sh

set -euo pipefail

USO="uso: $0 antes|despues (02) | [--prueba] (06)"
NOMBRE="$(basename -- "$0")"

: "${THORIAPP_C3_ENTORNO:?falta THORIAPP_C3_ENTORNO: haz 'source <entorno>/entorno.env'}"
: "${THORIAPP_HOME_REAL:?falta THORIAPP_HOME_REAL: la ruta del HOME real del anfitrión}"

[[ -d "$THORIAPP_HOME_REAL" ]] || {
  echo "ERROR: THORIAPP_HOME_REAL no es un directorio: $THORIAPP_HOME_REAL" >&2
  exit 1
}

# El HOME real no puede ser el aislado: sería el defecto que este script evita.
RAIZ_AISLADA="$(cd -- "$THORIAPP_C3_ENTORNO" && pwd)"
HOME_REAL_CANONICO="$(cd -- "$THORIAPP_HOME_REAL" && pwd)"
case "$HOME_REAL_CANONICO" in
  "$RAIZ_AISLADA"|"$RAIZ_AISLADA"/*)
    echo "ERROR: THORIAPP_HOME_REAL ('$HOME_REAL_CANONICO') está DENTRO del entorno aislado." >&2
    echo "La integridad mediría el árbol aislado y siempre saldría OK." >&2
    exit 1 ;;
esac

AQUI="$(cd -- "$(dirname -- "$0")" && pwd)"
C3="${THORIAPP_C3_SCRIPTS:-$AQUI/../../validacion-c3/scripts}"
[[ -d "$C3" ]] || { echo "ERROR: no encuentro los scripts de C.3 en $C3" >&2; exit 1; }

case "$NOMBRE" in
  02-real.sh)
    [[ $# -eq 1 && ( "$1" == "antes" || "$1" == "despues" ) ]] || { echo "$USO" >&2; exit 2; }
    echo "Integridad ($1) sobre el HOME REAL: $HOME_REAL_CANONICO"
    echo "  (el entorno aislado sigue siendo $THORIAPP_C3_ENTORNO)"
    HOME="$HOME_REAL_CANONICO" exec "$C3/02-comprobar-integridad.sh" "$1"
    ;;
  06-real.sh)
    echo "Vigilancia sobre el HOME REAL: $HOME_REAL_CANONICO"
    HOME="$HOME_REAL_CANONICO" exec "$C3/06-vigilar-escrituras.sh" "$@"
    ;;
  *)
    echo "llámame como 02-real.sh o 06-real.sh" >&2; exit 2 ;;
esac
