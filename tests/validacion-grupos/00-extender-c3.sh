#!/usr/bin/env bash
# 00-extender-c3.sh — colchón de aislamiento sobre la infraestructura de C.3.
#
# POR QUÉ HACE FALTA
#   `01-preparar-entorno.sh` de C.3 aísla XDG_CONFIG_HOME, XDG_CACHE_HOME, XDG_DATA_HOME y
#   TMPDIR, pero **no** `HOME`. Y `steam_roots()` (src-tauri/src/steam.rs) construye sus
#   rutas desde `$HOME`:
#
#       $HOME/.local/share/Steam
#       $HOME/.steam/steam
#       $HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam
#
#   `XDG_CONFIG_HOME` no redirige ninguna de las tres. Con la preparación de C.3 tal cual,
#   la app leería la biblioteca de Steam **real** durante la validación. Es lectura, no
#   escritura (Steam nunca se modifica), pero deja de ser una ejecución aislada: la
#   validación deja de medir lo que dice medir.
#
#   Este script NO sustituye a C.3: se ejecuta **después** de `01-preparar-entorno.sh` y
#   añade a su `entorno.env` un `HOME` propio, vacío de Steam. Todo lo demás (integridad,
#   vigilancia, cerrojo de instancia, fixtures) sigue siendo el de C.3.
#
# Uso:
#   ./00-extender-c3.sh <ruta-al-entorno-creado-por-01>

set -euo pipefail
umask 077

ENTORNO="${1:?uso: $0 <entorno creado por 01-preparar-entorno.sh>}"
ENTORNO="$(cd -- "$ENTORNO" && pwd)"

[[ -f "$ENTORNO/entorno.env" ]] || {
  echo "ERROR: $ENTORNO no tiene entorno.env. ¿Lo creó 01-preparar-entorno.sh?" >&2
  exit 1
}

# Ya extendido: no se duplica ni se reescribe (protege la marca de idempotencia).
if grep -q '^export HOME=' "$ENTORNO/entorno.env"; then
  echo "AVISO: el entorno ya tiene HOME propio; no se toca."
  grep '^export HOME=' "$ENTORNO/entorno.env"
  exit 0
fi

HOME_AISLADO="$ENTORNO/home"
if [[ -L "$HOME_AISLADO" ]]; then
  echo "ERROR: $HOME_AISLADO es un enlace simbólico." >&2
  exit 1
fi
mkdir -p -- "$HOME_AISLADO"

# El HOME aislado debe estar VACÍO de rutas de Steam: es todo el punto del ejercicio.
for ruta in ".steam" ".local/share/Steam" ".var/app/com.valvesoftware.Steam"; do
  if [[ -e "$HOME_AISLADO/$ruta" ]]; then
    echo "ERROR: el HOME aislado contiene $ruta. Abortando." >&2
    exit 1
  fi
done

# XDG_STATE_HOME: `dirs` lo consulta y algunas rutas de estado no caen en XDG_DATA_HOME.
# C.3 no lo fija; se fija aquí para que nada caiga en el HOME real.
cat >> "$ENTORNO/entorno.env" <<EOF

# ── Extensión para la validación de grupos (5.4.2) ────────────────────────────
# HOME propio: lo que impide que steam_roots() vea la biblioteca real.
export HOME="$HOME_AISLADO"
export XDG_STATE_HOME="$ENTORNO/data/state"
EOF

echo "HOME aislado añadido al entorno:"
echo "  HOME = $HOME_AISLADO   (sin .steam, sin .local/share/Steam)"
echo "  XDG_STATE_HOME = $ENTORNO/data/state"
echo
echo "Verificación:"
for v in HOME XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME XDG_STATE_HOME TMPDIR; do
  printf '  %-16s %s\n' "$v" "$(grep -oP "(?<=^export $v=\")[^\"]*" "$ENTORNO/entorno.env" | tail -1)"
done
