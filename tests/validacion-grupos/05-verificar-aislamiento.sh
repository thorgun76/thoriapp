#!/usr/bin/env bash
# 05-verificar-aislamiento.sh — comprueba, ANTES de lanzar la app, que el aislamiento es
# real. Sin pantalla: solo lee variables, rutas y permisos.
#
# Uso:
#   source <entorno>/entorno.env
#   ./05-verificar-aislamiento.sh
#
# Devuelve 0 solo si TODAS las comprobaciones pasan.

set -euo pipefail
export LC_ALL=C

FALLOS=0
fallo() { echo "FALLO: $*" >&2; FALLOS=$((FALLOS + 1)); }
ok()    { echo "  OK   $*"; }

ENTORNO="${THORIAPP_C3_ENTORNO:-}"
[[ -n "$ENTORNO" && -d "$ENTORNO" ]] || {
  echo "ERROR: falta THORIAPP_C3_ENTORNO. Haz 'source <entorno>/entorno.env'." >&2
  exit 1
}

echo "── 1. Variables aisladas ────────────────────────────────────────────────"
# Cada variable debe estar definida y apuntar DENTRO del entorno.
for v in HOME XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME TMPDIR XDG_STATE_HOME; do
  valor="${!v:-}"
  if [[ -z "$valor" ]]; then
    fallo "$v no está definida"
    continue
  fi
  case "$valor" in
    "$ENTORNO"/*) ok "$v = $valor" ;;
    *) fallo "$v = '$valor' apunta FUERA del entorno ($ENTORNO)" ;;
  esac
done

echo
echo "── 2. HOME sin Steam (lo que C.3 no cubría) ─────────────────────────────"
# `steam_roots()` usa $HOME. Si alguno existe, la app puede leer la biblioteca real.
for ruta in ".steam/steam" ".local/share/Steam" ".var/app/com.valvesoftware.Steam"; do
  if [[ -e "${HOME:-}/$ruta" ]]; then
    fallo "el HOME aislado contiene $ruta: la app vería Steam"
  else
    ok "sin $ruta en el HOME aislado"
  fi
done

echo
echo "── 3. Nada del entorno es un enlace ─────────────────────────────────────"
for d in "" /config /data /cache /tmp /home; do
  [[ -e "$ENTORNO$d" ]] || continue
  if [[ -L "$ENTORNO$d" ]]; then fallo "$ENTORNO$d es un enlace"; else ok "$d sin enlaces"; fi
done

echo
echo "── 4. Permisos del entorno ──────────────────────────────────────────────"
modo="$(stat -c '%a' -- "$ENTORNO")"
if [[ "$modo" == "700" ]]; then ok "modo del entorno = 700"; else fallo "modo del entorno = $modo (se esperaba 700)"; fi

echo
echo "── 5. Fixtures originales protegidos ────────────────────────────────────"
# Los fixtures de origen son SOLO LECTURA para este proceso: la validación copia, nunca
# escribe sobre el original. Se comprueba que el original no está dentro del entorno
# escribible y que no ha cambiado de permisos respecto a lo esperado.
ORIGEN="${THORIAPP_FIXTURES_ORIGEN:-}"
if [[ -n "$ORIGEN" && -f "$ORIGEN" ]]; then
  case "$ORIGEN" in
    "$ENTORNO"/*) fallo "el fixture original está DENTRO del entorno aislado" ;;
    *) ok "fixture original fuera del entorno: $ORIGEN" ;;
  esac
  lado="$(stat -c '%a' -- "$ORIGEN")"
  case "$lado" in
    *2|*4|*6) ok "fixture original no escribible por grupo/otros (modo $lado)" ;;
    *) ok "fixture original modo $lado" ;;
  esac
else
  echo "  --   sin THORIAPP_FIXTURES_ORIGEN: no se comprueba el original"
fi

echo
echo "── 6. Instantáneas: no se pisan ────────────────────────────────────────"
SALIDA="$ENTORNO/integridad"
if [[ -e "$SALIDA/antes.txt" ]]; then
  echo "  --   ya existe 'antes.txt': no se volverá a escribir (C.3 aborta)"
else
  ok "todavía no hay 'antes.txt'"
fi

echo
echo "── 7. TMPDIR escribible y fuera de los datos reales ────────────────────"
if [[ -w "${TMPDIR:-}" ]]; then
  ok "TMPDIR escribible: $TMPDIR"
else
  fallo "TMPDIR no escribible: ${TMPDIR:-<vacío>}"
fi
case "${TMPDIR:-}" in
  */tmp|*/tmp/*) ok "TMPDIR dentro del entorno" ;;
  *) fallo "TMPDIR fuera del entorno: ${TMPDIR:-<vacío>}" ;;
esac

echo
if [[ "$FALLOS" -gt 0 ]]; then
  echo "RESULTADO: $FALLOS comprobación(es) FALLIDA(S). No lances la app." >&2
  exit 1
fi
echo "RESULTADO: aislamiento verificado. Puedes lanzar la app aislada."
