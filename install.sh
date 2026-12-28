#!/bin/bash
# Preparación de dependencias de Thoriapp desde la raíz del proyecto.
set -e

fallar() {
    printf 'Error: %s\n' "$*" >&2
    exit 1
}

[[ $UID -ne 0 && $EUID -ne 0 ]] || fallar 'Ejecuta el instalador como usuario sin privilegios.'

for archivo in package.json package-lock.json .node-version src-tauri/tauri.conf.json; do
    [[ -f "$archivo" && -r "$archivo" && -s "$archivo" ]] ||
        fallar "Archivo requerido ausente, ilegible o vacío: $archivo. Ejecuta desde la raíz del proyecto."
done

command -v node >/dev/null || fallar 'Node.js no está disponible.'
command -v npm >/dev/null || fallar 'npm no está disponible.'

# Leer la referencia exacta y los iconos directamente de sus fuentes versionadas.
# No generar recursos ni modificar el entorno antes de validar.
version_requerida=$(node - <<'JS'
const fs = require('node:fs');
try {
    const version = fs.readFileSync('.node-version', 'utf8');
    const match = /^(\d+\.\d+\.\d+)(?:\r?\n)?$/.exec(version);
    if (!match || match[0] !== version) throw new Error('.node-version no contiene una versión exacta válida');
    console.log(match[1]);
} catch (error) {
    console.error(`Error: ${error.message}`);
    process.exitCode = 1;
}
JS
) || fallar 'No se pudo leer la versión requerida de Node.js.'
version_actual=$(node --version) || fallar 'No se pudo consultar la versión de Node.js.'
[[ "$version_actual" == "v$version_requerida" ]] ||
    fallar "Node.js requerido: v$version_requerida; encontrado: $version_actual. Selecciona la versión requerida antes de continuar."

node - <<'JS'
const fs = require('node:fs');
const path = require('node:path');
try {
    const config = JSON.parse(fs.readFileSync('src-tauri/tauri.conf.json', 'utf8'));
    const icons = config.bundle?.icon;
    if (!Array.isArray(icons) || icons.length === 0) throw new Error('bundle.icon no contiene recursos');
    for (const icon of icons) {
        if (typeof icon !== 'string' || !icon || path.isAbsolute(icon) || icon.split('/').includes('..')) {
            throw new Error('Ruta inválida en bundle.icon');
        }
        const file = path.join('src-tauri', icon);
        if (!fs.statSync(file).isFile() || fs.statSync(file).size === 0) throw new Error(`Icono inválido o vacío: ${file}`);
        fs.accessSync(file, fs.constants.R_OK);
    }
} catch (error) {
    console.error(`Error al comprobar los iconos versionados: ${error.message}`);
    process.exitCode = 1;
}
JS

printf 'Instalando dependencias de Thoriapp con el lockfile...\n'
npm ci --include=dev

printf '\nPreparación de dependencias completada.\n'
printf 'Para ejecutar: npm run tauri dev\n'
printf 'Para compilar: npm run tauri build\n'
