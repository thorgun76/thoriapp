import { translator, type Translate } from '../i18n/recursos';

/** Utilidades de formato compartidas por las vistas de pruebas. */

/** Tiers de ProtonDB, de mejor a peor. `pending` = aún sin reportes suficientes. */
export const PROTONDB_TIERS = ['platinum', 'gold', 'silver', 'bronze', 'borked', 'pending'] as const;
export type ProtonTier = (typeof PROTONDB_TIERS)[number];

const traducirEs = translator('es');

/**
 * `platinum` → "Platino", `borked` → "No funciona", `pending` → "Pendiente".
 *
 * Antes esta traducción estaba copiada dentro de CompatTab y la tarjeta del comando
 * se dejaba el valor crudo en inglés ("ProtonDB: borked"). Con `pending` pasaba lo
 * mismo: se enseñaba "Pending" tal cual, que no está traducido en ninguna parte.
 */
export function tierLabel(tier: string | null | undefined, t: Translate = traducirEs): string {
  switch ((tier ?? '').toLowerCase()) {
    case 'platinum':
      return t('proton.platinum.label');
    case 'gold':
      return t('proton.gold.label');
    case 'silver':
      return t('proton.silver.label');
    case 'bronze':
      return t('proton.bronze.label');
    case 'borked':
      return t('proton.borked.label');
    case 'pending':
      return t('proton.pending.label');
    default:
      // Un tier desconocido (ProtonDB añade valores nuevos) se enseña tal cual.
      return tier ?? '';
  }
}

/**
 * Color del texto del tier, como valor CSS.
 *
 * Vive aquí y no en cada componente porque la misma escalera estaba copiada en
 * CompatTab (un ternario) y en Proton Pulse (un mapa), y al añadir `pending` una
 * de las dos copias lo pintaba de rojo («no funciona») cuando solo significa
 * «aún no hay reportes». Platino es metal claro, no verde: verde ya lo usa el
 * distintivo de «Linux nativo».
 */
export function tierTextColor(tier: string | null | undefined): string {
  switch ((tier ?? '').toLowerCase()) {
    case 'platinum':
      return 'var(--platinum)';
    case 'gold':
      return 'var(--caution)';
    case 'bronze':
      return 'var(--bronze)';
    case 'silver':
      return 'var(--silver)';
    case 'pending':
      return 'var(--text-muted)';
    default:
      // Desconocido o borked: el aviso más conservador.
      return 'var(--error)';
  }
}

/**
 * Qué significa el tier para quien lo lee: un "Oro" no dice si hay que activar
 * ajustes ni si el multijugador va a funcionar.
 */
export function tierDescription(tier: string | null | undefined, t: Translate = traducirEs): string | null {
  switch ((tier ?? '').toLowerCase()) {
    case 'platinum':
      return t('proton.platinum.detail');
    case 'gold':
      return t('proton.gold.detail');
    case 'silver':
      return t('proton.silver.detail');
    case 'bronze':
      return t('proton.bronze.detail');
    case 'borked':
      return t('proton.borked.detail');
    case 'pending':
      return t('proton.pending.detail');
    default:
      return null;
  }
}

/** 90 → "1 min 30 s", 60 → "1 min", 45 → "45 s". */
export function fmtDuration(totalSeconds: number): string {
  const s = Math.round(totalSeconds);
  if (s < 60) return `${s} s`;
  const m = Math.floor(s / 60);
  const rest = s % 60;
  return rest === 0 ? `${m} min` : `${m} min ${rest} s`;
}

/** Fecha ISO → "07/11/2026, 11:36:12" (o el texto original si no es una fecha). */
export function formatTimestamp(timestamp: string): string {
  try {
    const date = new Date(timestamp);
    if (Number.isNaN(date.getTime())) return timestamp;
    return date.toLocaleString('es-ES', {
      day: '2-digit',
      month: '2-digit',
      year: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    });
  } catch {
    return timestamp;
  }
}

/**
 * Interpreta una fecha **local sin zona** escrita por Rust (`YYYY-MM-DD HH:MM:SS`).
 *
 * ## Formatos aceptados
 *
 * El formato que escribe Rust es `YYYY-MM-DD HH:MM:SS`. Se aceptan además, sin ampliar más:
 *
 * - separador `T` en lugar del espacio (`YYYY-MM-DDTHH:MM:SS`), porque es la grafía ISO
 *   equivalente del mismo instante local;
 * - segundos opcionales (`YYYY-MM-DD HH:MM`);
 * - solo la fecha (`YYYY-MM-DD`), que se interpreta a las 00:00:00 locales.
 *
 * No se acepta zona horaria, fracciones de segundo ni formatos localizados: si aparecen, la
 * fecha se considera **no disponible**, en lugar de adivinar en qué huso fue escrita.
 *
 * ## Por qué no se usa `new Date(texto)` a secas
 *
 * Rust escribe la hora **local del equipo** con `format("%Y-%m-%d %H:%M:%S")`, sin zona.
 * `new Date("2026-01-02 11:00:00")` depende del motor: unos lo leen como hora local y otros
 * lo rechazan. Y `new Date("2026-01-02T11:00:00")` —con la «T» y sin zona— lo interpreta
 * el estándar como **hora local**, pero basta añadir una `Z` para que el mismo texto pase a
 * ser UTC y la fecha se desplace horas según el huso del equipo.
 *
 * Aquí los campos se extraen y se componen a mano con el constructor local de `Date`. No hay
 * conversión de zona en ningún sentido: el instante que se compara es el que se escribió.
 *
 * Devuelve `null` cuando el texto está vacío, no tiene el formato esperado o la fecha **no
 * existe en el calendario** (`2026-02-30`, `2026-13-01`). `Date` normaliza esos valores en
 * silencio —el 30 de febrero pasa a ser el 2 de marzo—, así que se comprueba que los campos
 * compuestos coinciden con los escritos antes de aceptarla.
 */
export function parseFechaLocal(texto: string | null | undefined): Date | null {
  if (!texto) return null;
  // Admite el separador de Rust (espacio) y el ISO (`T`), con segundos opcionales. Ver
  // «Formatos aceptados» arriba: es la lista cerrada, no se amplía sin justificarlo.
  const m = /^(\d{4})-(\d{2})-(\d{2})(?:[ T](\d{2}):(\d{2})(?::(\d{2}))?)?$/.exec(texto.trim());
  if (!m) return null;
  const [y, mo, d, h = 0, mi = 0, s = 0] = [m[1], m[2], m[3], m[4], m[5], m[6]].map((v) =>
    v == null ? null : Number(v)
  ) as (number | null)[];
  if (y == null || mo == null || d == null) return null;
  const campos: [number, number, number, number, number, number] = [
    y,
    mo,
    d,
    h ?? 0,
    mi ?? 0,
    s ?? 0,
  ];
  // Cada campo tiene un rango; fuera de él la fecha no existe.
  const LIMITES: [number, number, number, number, number, number] = [
    Number.POSITIVE_INFINITY, 12, 31, 23, 59, 59,
  ];
  if (campos.some((v, i) => v < (i === 0 ? 1 : 0) || v > LIMITES[i])) return null;
  const date = new Date(campos[0], campos[1] - 1, campos[2], campos[3], campos[4], campos[5]);
  // Una fecha inexistente se normaliza en silencio al mes siguiente: se rechaza. Se comparan
  // los seis campos compuestos con los escritos.
  const compuestos = [
    date.getFullYear(),
    date.getMonth() + 1,
    date.getDate(),
    date.getHours(),
    date.getMinutes(),
    date.getSeconds(),
  ];
  return compuestos.every((v, i) => v === campos[i]) ? date : null;
}

/**
 * ¿La fecha escrita es un instante válido del calendario?
 *
 * Se apoya en [`parseFechaLocal`], así que rechaza tanto el texto mal formado como la fecha
 * imposible del calendario. No se usa `Number.isNaN(Date.parse(...))` porque es justo lo que
 * acepta `2026-02-30` convirtiéndolo en marzo.
 */
export function esFechaValida(texto: string | null | undefined): boolean {
  return parseFechaLocal(texto) !== null;
}

/**
 * Ordena por una fecha **descendente** dejando al final las inválidas.
 *
 * [T6] La comparación de textos `YYYY-MM-DD HH:MM:SS` funcionaría para ordenar, pero no
 * valida el calendario ni distingue un formato inesperado: una cadena vacía o `"---"`
 * acabaría ordenada como si fuera una fecha. Aquí una fecha que no se puede interpretar no
 * participa en el orden.
 *
 * Las inválidas van **al final, conservando su orden relativo**: descartarlas ocultaría
 * registros del usuario y colocarlas al principio sugeriría que son las más recientes. Y un
 * empate de fechas válidas conserva también el orden de entrada, para que el resultado sea
 * estable y no dependa del motor.
 *
 * **No muta el array de entrada**: devuelve una copia.
 */
export function ordenarPorFechaDesc<T>(
  items: readonly T[],
  fechaDe: (item: T) => string | null | undefined
): T[] {
  const validas: { item: T; t: number; i: number }[] = [];
  const invalidas: { item: T; i: number }[] = [];
  items.forEach((item, i) => {
    const fecha = parseFechaLocal(fechaDe(item));
    if (fecha) validas.push({ item, t: fecha.getTime(), i });
    else invalidas.push({ item, i });
  });
  validas.sort((a, b) => (a.t === b.t ? a.i - b.i : b.t - a.t));
  return [...validas.map((v) => v.item), ...invalidas.map((v) => v.item)];
}

/**
 * Texto para una fecha de guardado que **puede** faltar o no ser interpretable.
 *
 * [T6] Es el único lugar donde se decide qué texto ve el usuario cuando `saved_at` no sirve.
 * Todas las superficies (lista, subtítulo y detalle) usan esto mismo, para que no puedan dar
 * interpretaciones distintas del mismo dato.
 *
 * Distingue dos casos que no son lo mismo:
 *
 * - **No disponible** (vacío, ausente, formato inesperado o fecha imposible): se dice así,
 *   en lugar de enseñar la cadena cruda o inventar una fecha. Un dato ausente no es una
 *   fecha.
 * - **Fecha válida**: se formatea a partir del instante local ya validado, no volviendo a
 *   interpretar el texto.
 *
 * No devuelve nunca `null`: si la fecha no se puede usar, el texto lo explica. Así ninguna
 * superficie puede quedarse muda por accidente.
 */
export function formatearFechaDeGuardado(texto: string | null | undefined): string {
  const fecha = parseFechaLocal(texto);
  if (!fecha) return 'Fecha de guardado no disponible';
  return fecha.toLocaleString('es-ES', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  });
}

/** ¿Se puede usar esta fecha de guardado, o hay que decir que no está disponible? */
export function hayFechaDeGuardado(texto: string | null | undefined): boolean {
  return parseFechaLocal(texto) !== null;
}

/**
 * [F6] La frase completa de la fecha de guardado, rótulo incluido.
 *
 * `formatearFechaDeGuardado` devuelve un **valor** cuando la fecha sirve, pero una **frase
 * entera** cuando no. Anteponerle el rótulo, como hacían las dos superficies que la
 * enseñan, producía «Guardada el Fecha de guardado no disponible»: el aviso se leía como si
 * fuera una fecha. Aquí se decide una sola vez cuál de las dos cosas se pinta, y quien
 * llama no compone texto.
 *
 * - Fecha válida: `Guardada el <fecha local>`.
 * - Sin fecha utilizable: `Fecha de guardado no disponible`, sin prefijo.
 *
 * No se rellena con la fecha de la prueba: son datos distintos.
 */
export function textoDeFechaDeGuardado(
  texto: string | null | undefined,
  rotulo = 'Guardada el'
): string {
  if (!hayFechaDeGuardado(texto)) return 'Fecha de guardado no disponible';
  return `${rotulo} ${formatearFechaDeGuardado(texto)}`;
}

/**
 * Texto normalizado para buscar por nombre de juego.
 *
 * Todo en minúsculas y sin acentos, para que «pokemon» encuentre «Pokémon» y
 * «lords of the fallen» encuentre «Lords of the Fallen». No se toca nada más:
 * quitar signos haría que «Fallout 4» y «Fallout: 4» se confundieran, y no
 * queremos inventar coincidencias que el usuario no espera.
 */
export function normalizeForSearch(text: string): string {
  return text
    .toLowerCase()
    // NFD separa la letra de su acento y el rango 0300–036F son las marcas
    // diacríticas sueltas: al quitarlas queda la letra base.
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '');
}

/** ¿El nombre del juego coincide con lo que hay escrito en el buscador? */
export function matchesSearch(name: string, query: string): boolean {
  const q = normalizeForSearch(query.trim());
  if (!q) return true;
  return normalizeForSearch(name).includes(q);
}
