#!/usr/bin/env bash
# 01-crear-entorno.sh — crea el entorno aislado de C.3 y devuelve SU RUTA, sola.
#
# POR QUÉ EXISTE
#   `01-preparar-entorno.sh` de C.3 informa del entorno dentro de un **banner legible**:
#
#       Entorno aislado creado:
#         /tmp/thoriapp-validacion-c3/entorno-a1B2c3D4
#         ...
#       Siguiente paso:
#         source "..."        <-- esto es lo último que imprime
#
#   `tail -1` no devuelve la ruta: devuelve la última línea del banner. El guion anterior
#   usaba `tail -1` y rompía la Terminal 1 en el primer paso.
#
#   Sin modificar C.3, este envoltorio toma la ruta de donde **sí** es fiable: el
#   `entorno.env` que el propio script acaba de escribir, o el nombre del directorio
#   creado. Devuelve una única línea con la ruta y nada más.
#
# Uso:
#   ENTORNO=$(./01-crear-entorno.sh)

set -euo pipefail

AQUI="$(cd -- "$(dirname -- "$0")" && pwd)"
C3="${THORIAPP_C3_SCRIPTS:-$AQUI/../../validacion-c3/scripts}"
PREPARAR="$C3/01-preparar-entorno.sh"

[[ -x "$PREPARAR" ]] || { echo "ERROR: no encuentro $PREPARAR" >&2; exit 1; }

# Se ejecuta tal cual (su salida legible se descarta) y se busca el `entorno.env` más
# reciente: es el que acaba de escribir. No se usa `tail -1` sobre su salida.
SALIDA="$("$PREPARAR")" || { echo "$SALIDA" >&2; exit 1; }

RUTA=""
# 1) La ruta aparece en el banner como línea indentada que empieza por '/' o contiene
#    'entorno-'. Se prefiere la que de verdad tiene entorno.env dentro.
while IFS= read -r linea; do
  candidata="$(printf '%s' "$linea" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//')"
  case "$candidata" in
    /*) [[ -f "$candidata/entorno.env" ]] && { RUTA="$candidata"; break; } ;;
  esac
done <<< "$SALIDA"

# 2) Respaldo: el entorno más reciente de la raíz base.
if [[ -z "$RUTA" ]]; then
  RUTA="$(ls -dt "${THORIAPP_C3_RAIZ:-${HOME:?}/thoriapp-validacion-c3}"/entorno-* 2>/dev/null | head -1 || true)"
fi

[[ -n "$RUTA" && -f "$RUTA/entorno.env" ]] || {
  echo "ERROR: no se pudo determinar la ruta del entorno." >&2
  echo "Salida de 01-preparar-entorno.sh:" >&2
  echo "$SALIDA" >&2
  exit 1
}

printf '%s\n' "$RUTA"
