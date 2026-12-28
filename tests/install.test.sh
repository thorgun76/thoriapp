#!/bin/bash
# Regresiones aisladas: Node real para lectura JSON, versión y npm simulados.
set -euo pipefail
[[ $UID -ne 0 && $EUID -ne 0 ]] || { echo 'Ejecutar pruebas sin privilegios.' >&2; exit 1; }
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
real_node=$(command -v node)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export REAL_NODE="$real_node"
count=0

fixture() {
    project="$work/$1"
    mkdir -p "$project/bin" "$project/src-tauri"
    cp "$root/install.sh" "$root/.node-version" "$root/package.json" "$root/package-lock.json" "$project/"
    cp "$root/src-tauri/tauri.conf.json" "$project/src-tauri/"
    cp -R "$root/src-tauri/icons" "$project/src-tauri/"
    printf 'dato ajeno\n' > "$project/datos.json"
    printf 'cache existente\n' > "$project/cache.txt"
    cat > "$project/bin/node" <<'SH'
#!/bin/bash
if [[ ${1-} == --version ]]; then
    if [[ ${NODE_VERSION_RC:-0} != 0 ]]; then echo "Fallo node simulado" >&2; exit "$NODE_VERSION_RC"; fi
    printf '%s\n' "${TEST_VERSION:-v$(<.node-version)}"
else
    exec "$REAL_NODE" "$@"
fi
SH
    cat > "$project/bin/npm" <<'SH'
#!/bin/bash
printf '%s\n' "$*" >> npm.log
printf '%s\n' "${NODE_ENV-}" >> npm-env.log
if [[ ${NPM_RC:-0} != 0 ]]; then echo 'Fallo npm simulado' >&2; fi
exit "${NPM_RC:-0}"
SH
    chmod +x "$project/bin/node" "$project/bin/npm"
}

snapshot() {
    (cd "$project"; find . -type f ! -name npm.log ! -name npm-env.log -print0 | sort -z | xargs -0 sha256sum)
}

run() {
    local expected=$1 message=$2 rc=0
    shift 2
    snapshot > "$work/before"
    (cd "$project"; env PATH="$project/bin" "$@" /bin/bash install.sh) > "$work/out" 2>&1 || rc=$?
    [[ $rc == "$expected" ]] || { cat "$work/out"; echo "RC esperado $expected, real $rc" >&2; exit 1; }
    grep -Fq "$message" "$work/out"
    snapshot > "$work/after"
    cmp "$work/before" "$work/after"
    if [[ $expected != 0 ]]; then ! grep -Fq 'Preparación de dependencias completada' "$work/out" || exit 1; fi
}

reject() {
    run 1 "$1" "${@:2}"
    [[ ! -e "$project/npm.log" ]]
}
pass() { count=$((count+1)); printf 'OK %s\n' "$1"; }

fixture R01; run 0 'Preparación de dependencias completada'; [[ $(<"$project/npm.log") == 'ci --include=dev' ]]; pass R01
fixture R02; rm "$project/bin/node"; reject 'Node.js no está disponible'; pass R02
fixture R03; reject 'Node.js requerido:' TEST_VERSION=v0.0.0; pass R03
fixture R04; rm "$project/.node-version"; reject '.node-version'; pass R04
fixture R05; printf '22\n' > "$project/.node-version"; reject '.node-version'; pass R05
fixture R06; rm "$project/bin/npm"; reject 'npm no está disponible'; pass R06
fixture R07; rm "$project/package.json"; reject 'package.json'; pass R07
fixture R08a; rm "$project/package-lock.json"; reject 'package-lock.json'; pass R08a
fixture R08b; : > "$project/package-lock.json"; reject 'package-lock.json'; pass R08b
fixture R09; rm "$project/src-tauri/icons/icon.icns"; reject 'icon.icns'; pass R09
fixture R10; : > "$project/src-tauri/icons/icon.ico"; reject 'icon.ico'; pass R10
fixture R11; run 42 'Fallo npm simulado' NPM_RC=42; [[ $(<"$project/npm.log") == 'ci --include=dev' ]]; pass R11
fixture R12; run 0 'Preparación de dependencias completada' NODE_ENV=production; [[ $(<"$project/npm-env.log") == production && $(<"$project/npm.log") == 'ci --include=dev' ]]; pass R12
fixture R13; run 0 'Preparación de dependencias completada'; [[ $(<"$project/npm.log") == 'ci --include=dev' ]]; pass R13
fixture R14; run 0 'Preparación de dependencias completada'; run 0 'Preparación de dependencias completada'; [[ $(<"$project/npm.log") == $'ci --include=dev\nci --include=dev' ]]; pass R14
fixture R15; run 0 'Preparación de dependencias completada'; pass R15
fixture R16; run 0 'Preparación de dependencias completada'; [[ $(<"$project/datos.json") == 'dato ajeno' && $(<"$project/cache.txt") == 'cache existente' ]]; pass R16
# Control estático de la guarda, sin ejecutar el instalador como root.
grep -Fq '[[ $UID -ne 0 && $EUID -ne 0 ]] || fallar' "$root/install.sh"; pass R17-estatico
fixture R18; printf '{' > "$project/src-tauri/tauri.conf.json"; reject 'Error al comprobar los iconos'; pass R18
fixture R19; printf '{"bundle":{"icon":[]}}' > "$project/src-tauri/tauri.conf.json"; reject 'bundle.icon'; pass R19
fixture R20; printf '{"bundle":{"icon":["icons/otro.png"]}}' > "$project/src-tauri/tauri.conf.json"; reject 'otro.png'; pass R20
fixture R21; printf '22.23.4\n\n' > "$project/.node-version"; reject '.node-version'; pass R21
fixture R22; reject 'No se pudo consultar la versión' NODE_VERSION_RC=17; pass R22
fixture R23; printf '{"bundle":{"icon":["icons/../tauri.conf.json"]}}' > "$project/src-tauri/tauri.conf.json"; reject 'Ruta inválida'; pass R23
printf '%s controles superados (incluido R17 estático).\n' "$count"
