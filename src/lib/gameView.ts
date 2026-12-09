/**
 * Lógica de la vista de juego que no toca React: resumen de impactos, filtro de
 * ajustes, memoria de la pestaña por juego y detección de cambios sin guardar.
 *
 * Vive aparte para poder probarla sin montar App entera (que depende de Tauri).
 */
import type { Param } from './types';

// ==================== RESUMEN DE IMPACTOS ACTIVOS ====================

/** Orden de gravedad: el resumen enseña siempre el peor de los activos. */
const SEVERITY: Record<string, number> = {
  evitar: 5,
  dudoso: 4,
  medicion: 3,
  medio: 2,
  bajo: 1,
};

export interface ImpactSummary {
  /** Cuántos ajustes hay activos. */
  count: number;
  /** Peor impacto entre los activos (`null` si no hay ninguno). */
  worst: string | null;
  /** Texto corto para el chip del encabezado. */
  label: string;
  /** Clases Tailwind del chip, según la gravedad. */
  tone: 'none' | 'ok' | 'caution' | 'danger';
}

/**
 * Resume los impactos de los ajustes activos.
 *
 * Sirve para saber si se ha tocado algo delicado sin abrir la pestaña de
 * Optimización: con 20 parámetros, «3 ajustes activos» no dice si son inocuos.
 */
export function summarizeImpacts(params: Param[], enabled: boolean[]): ImpactSummary {
  const active = params.filter((_, i) => enabled[i] === true);

  if (active.length === 0) {
    return { count: 0, worst: null, label: 'Sin ajustes activos', tone: 'none' };
  }

  let worst: string | null = null;
  let worstScore = -1;
  for (const p of active) {
    const score = SEVERITY[p.impact] ?? 0;
    if (score > worstScore) {
      worstScore = score;
      worst = p.impact;
    }
  }

  // «evitar»/«dudoso» se pintan en rojo; «medicion» y «medio» en ámbar; el resto verde.
  const tone: ImpactSummary['tone'] =
    worst === 'evitar' || worst === 'dudoso'
      ? 'danger'
      : worst === 'medicion' || worst === 'medio'
        ? 'caution'
        : 'ok';

  const noun = active.length === 1 ? 'ajuste activo' : 'ajustes activos';
  return {
    count: active.length,
    worst,
    label: worst ? `${active.length} ${noun} · riesgo ${worst}` : `${active.length} ${noun}`,
    tone,
  };
}

// ==================== FILTRO DENTRO DE OPTIMIZACIÓN ====================

/**
 * Filtra parámetros por texto (título, valor o por qué) y por nivel de impacto.
 *
 * La lista es larga; buscar «FSR» a mano es tedioso. Se compara
 * sin acentos ni mayúsculas, igual que el buscador de la biblioteca.
 */
export function filterParams(
  params: Param[],
  query: string,
  impact: string | null,
  normalize: (text: string) => string = (t) => t.toLowerCase()
): Param[] {
  const q = normalize(query.trim());
  return params.filter((p) => {
    if (impact && p.impact !== impact) return false;
    if (!q) return true;
    return (
      normalize(p.title).includes(q) ||
      normalize(p.value).includes(q) ||
      normalize(p.simple_why || p.why).includes(q)
    );
  });
}

/**
 * Niveles de impacto presentes, para no ofrecer filtros vacíos.
 *
 * Además de `params` acepta valores sueltos (recomendaciones de motor o de
 * hardware cuyo impacto se conoce por su parámetro equivalente). Sin esto, un
 * nivel que solo existiera en una recomendación no tendría etiqueta y esa fila
 * quedaría inalcanzable con el filtro puesto.
 */
export function impactsPresent(params: Param[], extra: (string | null | undefined)[] = []): string[] {
  const seen = new Set<string>();
  for (const p of params) if (p.impact) seen.add(p.impact);
  for (const impact of extra) if (impact) seen.add(impact);
  return [...seen].sort((a, b) => (SEVERITY[b] ?? 0) - (SEVERITY[a] ?? 0));
}

// ==================== PESTAÑA RECORDADA POR JUEGO ====================

export type GameTab = 'compatibility' | 'recommendations';

const TAB_KEY = 'thoriapp:view:';

/**
 * Pestaña con la que se abre un juego: la última que usó el usuario en él.
 *
 * Reabrir un juego siempre en «Optimización» obliga a volver a «Compatibilidad»
 * cada vez que se quiere comprobar el anti-cheat.
 */
export function recallTab(
  appid: number,
  storage: Pick<Storage, 'getItem'> | null = null
): GameTab {
  const store = storage ?? (typeof localStorage === 'undefined' ? null : localStorage);
  if (!store) return 'recommendations';
  try {
    const saved = store.getItem(TAB_KEY + appid);
    return saved === 'compatibility' || saved === 'recommendations' ? saved : 'recommendations';
  } catch {
    // localStorage puede estar bloqueado (modo privado): no es motivo de error.
    return 'recommendations';
  }
}

/** Guarda la pestaña en la que se quedó el usuario para ese juego. */
export function rememberTab(
  appid: number,
  tab: GameTab,
  storage: Pick<Storage, 'setItem'> | null = null
): void {
  const store = storage ?? (typeof localStorage === 'undefined' ? null : localStorage);
  if (!store) return;
  try {
    store.setItem(TAB_KEY + appid, tab);
  } catch {
    // Sin persistencia se sigue funcionando: solo se pierde la comodidad.
  }
}

// ==================== ESTADO DE GUARDADO ====================

/** Lo que define un perfil guardado, para compararlo con el estado actual. */
export interface ProfileSnapshot {
  enabledParams: boolean[];
  selectedCommunityRecs: number[];
  selectedEngineRecs: number[];
  forceProton: boolean;
  manualCommand: string;
  useManualCommand: boolean;
  /**
   * Comando literal confirmado.
   *
   * Se compara además de los toggles porque dos configuraciones pueden tener los mismos
   * ajustes y un comando distinto: los argumentos que Thoriapp no reconoce no aparecen en
   * ningún toggle. Sin este campo, editar el comando a mano y volver a los mismos ajustes
   * se leía como «sin cambios» y se podía perder el texto al cambiar de perfil.
   *
   * Opcional para no romper las instantáneas que se construyan sin él (tests, llamadas
   * antiguas): ausente = no se compara.
   */
  comando?: string;
}

/**
 * Instantánea del estado actual de la vista de juego.
 *
 * Las selecciones se ordenan para que dos conjuntos iguales den la misma firma
 * aunque se hayan activado en distinto orden.
 */
export function snapshotOf(input: {
  enabled: boolean[];
  selectedCommunityRecs: Set<number>;
  selectedEngineRecs: Set<number>;
  forceProton: boolean;
  manualCommand: string;
  useManualCommand: boolean;
  /** Comando confirmado por el motor, si se conoce. */
  comando?: string;
}): ProfileSnapshot {
  return {
    enabledParams: input.enabled.map((v) => v === true),
    selectedCommunityRecs: [...input.selectedCommunityRecs].sort((a, b) => a - b),
    selectedEngineRecs: [...input.selectedEngineRecs].sort((a, b) => a - b),
    forceProton: input.forceProton,
    manualCommand: input.manualCommand.trim(),
    useManualCommand: input.useManualCommand,
    comando: input.comando,
  };
}

/** ¿Hay cambios sin guardar respecto al perfil guardado? */
export function isDirty(current: ProfileSnapshot, saved: ProfileSnapshot | null): boolean {
  // Sin perfil guardado no hay nada que perder todavía: no se avisa.
  if (!saved) return false;
  return (
    !mismosAjustesActivados(current.enabledParams, saved.enabledParams) ||
    signatureSinParams(current) !== signatureSinParams(saved)
  );
}

/**
 * ¿Los dos vectores de ajustes representan la misma configuración activa?
 *
 * `enabledParams` es **posicional**: el índice es el del parámetro en el catálogo. Un vector
 * corto no es «otro catálogo», es un perfil guardado antes de que existieran esos ajustes, y
 * el estado actual lo rellena con `false` hasta la longitud del catálogo. Por eso los `false`
 * **finales** y las posiciones ausentes son la misma cosa: ajustes desactivados al final.
 *
 * Se compara posición a posición y **no** el número de activos: `[true, false]` y
 * `[false, true]` tienen uno cada uno y son configuraciones distintas. Tampoco se eliminan
 * los `false` intermedios, porque ahí la posición sí distingue ajustes: con `[true, false,
 * true]` el hueco del medio es un parámetro real.
 */
function mismosAjustesActivados(a: boolean[], b: boolean[]): boolean {
  // Hasta la longitud **mayor**, no la menor: recortar por abajo dejaba fuera los ajustes
  // activos que solo tiene uno de los dos vectores y `[]` contra `[true]` salía sin cambios.
  // Más allá de su longitud, un vector vale `false` (posición ausente = desactivado).
  const fin = Math.max(largoEfectivo(a), largoEfectivo(b));
  for (let i = 0; i < fin; i++) {
    if ((a[i] === true) !== (b[i] === true)) return false;
  }
  return true;
}

/** Longitud sin los `false` finales: lo que queda es la parte que distingue configuraciones. */
function largoEfectivo(v: boolean[]): number {
  let fin = v.length;
  while (fin > 0 && v[fin - 1] === false) fin--;
  return fin;
}

const signatureSinParams = (s: ProfileSnapshot) =>
  JSON.stringify([
    s.selectedCommunityRecs,
    s.selectedEngineRecs,
    s.forceProton,
    s.manualCommand,
    s.useManualCommand,
    // Sin comando conocido no se compara: se prefiere no avisar a avisar de un cambio
    // que no se puede demostrar.
    s.comando ?? null,
  ]);

/**
 * La configuración contra la que se mide si abandonar la ficha perdería trabajo.
 *
 * No es lo mismo que `savedSnapshot`. Aquel responde a «¿difiere del perfil guardado?»,
 * que es la pregunta del indicador «Cambios sin guardar»; este responde a «¿el editor
 * tiene algo distinto de aquello con lo que empezó a contar?», que es la pregunta de la
 * navegación y del guardado.
 *
 * Se guardan **las dos** referencias a propósito: cargar un perfil mueve `guardada`
 * (volver a lo guardado no es un cambio), pero no mueve `inicial`, porque borrar ese
 * perfil después no convierte en persistida la configuración que quedó en el editor.
 */
export interface ConfiguracionDeReferencia {
  /** Cómo estaba la ficha al quedar lista. Sobrevive a cargar, guardar y borrar perfiles. */
  inicial: ProfileSnapshot;
  /** Instantánea del perfil cargado o guardado con éxito, si lo hay. */
  guardada: ProfileSnapshot | null;
}

/**
 * ¿Abandonar la configuración actual perdería trabajo?
 *
 * Es la pregunta de la navegación, no la del aviso. Se apoya en `isDirty` sin cambiar su
 * semántica ni sus consumidores: lo único que cambia es **contra qué** se compara, que
 * aquí puede ser también el estado inicial de la ficha.
 *
 * Nunca devuelve `true` sin referencia: sin saber de dónde se partió no se puede
 * demostrar que se pierde algo, y bloquear por no saberlo sería peor que no bloquear.
 */
export function hayCambiosRespectoA(
  actual: ProfileSnapshot,
  referencia: ConfiguracionDeReferencia | null,
): boolean {
  if (!referencia) return false;
  return isDirty(actual, referencia.guardada ?? referencia.inicial);
}

/**
 * Captura de la referencia inicial de **una** ficha.
 *
 * La clave es la instancia de ficha y **no** el comando. Antes la clave incluía el comando
 * confirmado, y como toda edición confirmada lo cambia, la segunda captura se hacía ya
 * sobre el estado editado: el punto de partida pasaba a ser el trabajo sin guardar y la
 * pérdida dejaba de detectarse justo cuando había algo que perder.
 *
 * `definitiva` distingue la captura del motor ya confirmado de la provisional que se toma
 * en la primera edición, cuando el motor todavía puede estar arrancando. Una provisional se
 * refina con la confirmación **conservando la instantánea que ya capturó**: la confirmación
 * solo dice «el motor terminó», no «el punto de partida es lo que hay ahora». Si se tomara
 * la instantánea del momento de confirmar, una edición hecha mientras el motor arrancaba
 * quedaría absorbida en la referencia y dejaría de detectarse como modificación. Una
 * definitiva no se vuelve a tocar nunca.
 */
export interface ReferenciaInicial {
  instancia: number;
  instantanea: ProfileSnapshot;
  definitiva: boolean;
}

/**
 * Calcula la referencia inicial que corresponde a este render.
 *
 * Devuelve la **misma** referencia cuando la ficha ya está capturada de forma definitiva y
 * solo la instancia cambia lo que se hereda: otra ficha nunca hereda la de la anterior.
 */
export function siguienteReferenciaInicial(
  previa: ReferenciaInicial | null,
  estado: {
    instancia: number;
    instantanea: ProfileSnapshot;
    /** Hay que capturar: el motor confirmó, o se fuerza por una primera edición. */
    capturar: boolean;
    /** La captura procede de un motor ya confirmado. */
    definitiva: boolean;
  },
): ReferenciaInicial | null {
  if (!estado.capturar) return previa;
  // Otra instancia: no se hereda nada de la ficha anterior.
  if (!previa || previa.instancia !== estado.instancia) {
    return {
      instancia: estado.instancia,
      instantanea: estado.instantanea,
      definitiva: estado.definitiva,
    };
  }
  // Captura ya definitiva: no la mueve ninguna edición posterior.
  if (previa.definitiva) return previa;
  // Provisional que el motor confirma: se marca como definitiva, pero **conserva** la
  // instantánea que capturó la primera edición. Lo que llega con la confirmación describe
  // el estado *después* de esa edición, y usarlo como punto de partida absorbería el cambio
  // del usuario: `hayCambiosRespectoA` dejaría de ver una modificación real.
  if (!estado.definitiva) return previa;
  return {
    instancia: estado.instancia,
    instantanea: previa.instantanea,
    definitiva: true,
  };
}

/**
 * Contexto de la ficha que había cuando empezó una operación asíncrona.
 *
 * Es lo que se compara al volver: si la ficha o el perfil cargado han cambiado, la respuesta
 * describe un contexto que ya no está en pantalla y no debe tocar nada.
 */
export interface ContextoDeFicha {
  /** Instancia de ficha: cerrar y reabrir el mismo juego crea una nueva. */
  instancia: number;
  /** Perfil cargado al empezar, o `null` si no había ninguno. */
  perfilId: string | null;
}

/**
 * ¿La operación que empezó en `origen` sigue siendo válida en `actual`?
 *
 * Se compara contra el contexto **vigente**, no contra el que se capturó en el cierre de la
 * promesa: un cierre congela el valor del render que la creó, así que al volver de un
 * `await` comparaba contra el pasado y siempre daba por buena la respuesta.
 *
 * Además de la instancia se exige el mismo perfil: cambiar o eliminar el perfil cargado a
 * mitad de un guardado también invalida sus respuestas.
 */
export function operacionVigente(origen: ContextoDeFicha, actual: ContextoDeFicha): boolean {
  return origen.instancia === actual.instancia && origen.perfilId === actual.perfilId;
}

// ==================== COMANDO RÁPIDO DESDE LA BIBLIOTECA ====================

const BASE_COMMAND = '%command%';

/**
 * Comando que se puede copiar de un juego sin abrir su vista.
 *
 * En la biblioteca no hay selección de ajustes, así que lo útil no es repetir el
 * `%command%` de partida (no aporta nada) sino el comando del perfil que el
 * usuario ya guardó para ese juego. Si no hay perfil guardado se devuelve `null`
 * y la tarjeta no ofrece copiar: un botón que copia `%command%` solo engaña.
 */
/**
 * Comando rápido de un juego, para copiarlo desde su tarjeta.
 *
 * Se empareja por la clave de identidad que calcula **Rust** (`juegoId`), no por AppID: con
 * AppID todos los juegos externos valen 0, así que la tarjeta de uno mostraba el comando
 * del perfil de otro. Sin identidad (`juegoId === null`) no hay comando rápido: no se puede
 * afirmar que un perfil sea de este juego.
 */
export function quickCommandFor(
  juegoId: string | null,
  profiles: { id: string; appid: number }[],
  /**
   * Comando de cada perfil, **por posición** en `profiles` (`null` = no reconstruible).
   *
   * No es un índice por id: dos perfiles históricos pueden compartirlo y entonces el comando
   * que se mostraba era el del gemelo.
   */
  profileCommands: Array<string | null>,
  /**
   * Clave de identidad de cada perfil, **por posición** en `profiles`.
   *
   * No se indexa por `id`: dos perfiles históricos pueden compartir id, y entonces el
   * índice por id devolvía la clave del gemelo, con lo que un juego acababa mostrando el
   * comando del perfil de otro. La posición es única por construcción.
   */
  clavesPorPerfil: Array<string | null> = []
): string | null {
  if (juegoId === null) return null;
  const own = profiles.filter((_, i) => clavesPorPerfil[i] === juegoId);
  if (own.length === 0) return null;

  // El primer perfil con comando real (los perfiles pueden viajar sin él).
  for (const [i, profile] of profiles.entries()) {
    if (clavesPorPerfil[i] !== juegoId) continue;
    const command = profileCommands[i];
    if (command && command.trim() && command.trim() !== BASE_COMMAND) return command.trim();
    void profile;
  }
  return null;
}

// ==================== CLASIFICACIÓN DE AJUSTES ====================

/**
 * Qué tipo de ajuste es, para la etiqueta de la tarjeta.
 *
 * Se deriva **solo de metadatos que ya existen** (`impact`, `experimental`, `warn`):
 * no hay una taxonomía nueva ni campos añadidos a `games.json`. Cada valor responde a
 * una pregunta distinta:
 *
 * - `diagnostico`: la herramienta sirve para **medir**, no para mejorar (`impact:
 *   'medicion'`). MangoHud es el caso claro: enseña FPS, no los sube.
 * - `riesgo`: se sabe que puede ir mal (`impact: 'evitar'`). `RADV_DEBUG=nofastclears`
 *   entra aquí: baja el rendimiento a propósito, es una herramienta de depuración.
 * - `experimental`: la evidencia es limitada o depende del entorno (`experimental: true`,
 *   o un `warn` que lo dice con esas palabras).
 * - `null`: ajuste normal. No lleva etiqueta: la mayoría no necesita una y llenar todas
 *   las tarjetas de chips es justo el ruido que se quiere quitar.
 */
export type ClaseAjuste = 'diagnostico' | 'riesgo' | 'experimental' | null;

export function claseDeAjuste(param: {
  impact?: string | null;
  experimental?: boolean;
  warn?: string | null;
}): ClaseAjuste {
  // El orden importa: un `evitar` es riesgo aunque también diga «experimental».
  if (param.impact === 'evitar') return 'riesgo';
  if (param.impact === 'medicion') return 'diagnostico';
  if (param.experimental === true) return 'experimental';
  if (param.warn && /^\s*experimental/i.test(param.warn)) return 'experimental';
  return null;
}

/** Etiqueta corta de cada clase. Solo se pinta cuando no es `null`. */
export const ETIQUETA_CLASE: Record<Exclude<ClaseAjuste, null>, string> = {
  diagnostico: 'Diagnóstico',
  riesgo: 'Riesgo',
  experimental: 'Experimental',
};

// ==================== AGRUPACIÓN DE PERFILES POR JUEGO ====================

/**
 * Nombre visible de cada lanzador admitido por el contrato de identidad de Rust.
 *
 * Las claves son exactamente las de `ESPACIOS_DE_IDENTIDAD` en `profiles.rs`: solo se
 * presentan, nunca se inventan. Un lanzador ausente de esta tabla **no** se traduce ni se
 * aproxima; se enseña su valor tal cual, porque decir «Steam» de un juego de un lanzador
 * desconocido sería una identidad falsa.
 */
const NOMBRE_DE_LANZADOR: Record<string, string> = {
  steam: 'Steam',
  heroic: 'Heroic',
  lutris: 'Lutris',
  heronite: 'Heronite',
};

/**
 * Etiqueta de lanzador a partir de la identidad **que acredita Rust**.
 *
 * Steam sale de `identidad.appid` (el discriminator del contrato), no de `appid === 0`: un
 * juego de Lutris puede traer el AppID de su versión de Steam y sigue siendo de Lutris.
 *
 * Heroic agrupa varias tiendas con espacios de ids propios, así que su espacio forma parte
 * de lo que distingue dos grupos y se conserva: `Heroic · Epic`.
 *
 * `sin_identidad` devuelve `null`: no se le atribuye ningún lanzador. Los perfiles
 * históricos suelen declarar `launcher` de todas formas, y para eso está `lanzadorDePerfil`.
 */
export function lanzadorDeIdentidad(
  identidad: import('./types').IdentidadDeJuego | null | undefined
): string | null {
  if (!identidad) return null;
  if (identidad.tipo === 'steam') return NOMBRE_DE_LANZADOR.steam;
  if (identidad.tipo === 'sin_identidad') return null;
  const nombre = NOMBRE_DE_LANZADOR[identidad.lanzador] ?? identidad.lanzador;
  return identidad.espacio ? `${nombre} · ${identidad.espacio}` : nombre;
}

/**
 * Lanzador declarado por el propio perfil persistido.
 *
 * Es un dato **declarado**, no inferido: se lee del campo `launcher` que el perfil guarda y
 * no se deduce del nombre del juego, del AppID, de la ruta ni de la carátula. Los perfiles
 * históricos sin identidad acreditada no tienen otra fuente, y sin él la fila se quedaría
 * sin lanzador en vez de atribuirse uno que no consta.
 */
export function lanzadorDePerfil(launcher: string | null | undefined): string | null {
  const clave = launcher?.trim().toLowerCase();
  if (!clave) return null;
  // Los nombres visibles son los mismos que los de la identidad: una sola tabla.
  return NOMBRE_DE_LANZADOR[clave] ?? (launcher as string).trim();
}

/** Escueto y en singular/plural correcto: «1 perfil», «2 perfiles». */
export function recuentoDePerfiles(n: number): string {
  return `${n} ${n === 1 ? 'perfil' : 'perfiles'}`;
}

/**
 * Línea secundaria de un grupo: `Steam · 2 perfiles`.
 *
 * Se omite el lanzador cuando no consta, en lugar de rellenarlo con un hueco o con una
 * suposición; el recuento va siempre.
 */
export function resumenDeGrupo(lanzador: string | null, n: number): string {
  return [lanzador, recuentoDePerfiles(n)].filter((t): t is string => Boolean(t)).join(' · ');
}

/**
 * Textos de la confirmación de borrado colectivo, con concordancia correcta.
 *
 * `n` es siempre el número de la **instantánea** confirmada: nunca el recuento actual del
 * grupo, que puede haber cambiado con la confirmación abierta. Lo que se anuncia tiene que
 * ser exactamente lo que se envía a Rust.
 */
export function textosDeBorradoDeGrupo(n: number, nombre: string) {
  const unico = n === 1;
  return {
    pregunta: unico
      ? `¿Eliminar el perfil de «${nombre}»?`
      : `¿Eliminar los ${n} perfiles de «${nombre}»?`,
    detalle: unico
      ? 'Se eliminará exactamente 1 perfil de este juego. No se puede deshacer.'
      : `Se eliminarán exactamente ${n} perfiles de este juego. No se puede deshacer.`,
    boton: unico ? 'Eliminar 1 perfil' : `Eliminar ${n} perfiles`,
  };
}

/** Un grupo de perfiles: todos los del **mismo juego acreditado**. */
export interface GrupoDePerfiles {
  /** Clave canónica del juego (la calcula Rust). `null` = sin asociación. */
  juego_id: string | null;
  /** Nombre del juego, tomado de los perfiles (Rust no inventa uno). */
  nombre: string;
  /** Lanzador, cuando los perfiles lo declaran. */
  lanzador: string | null;
  /** Posiciones (en la colección recibida) de los perfiles de este grupo. */
  indices: number[];
  /** ¿Es el grupo de perfiles históricos sin asociación? */
  sinAsociacion: boolean;
}

/**
 * Agrupa los perfiles por la identidad **que calcula Rust**.
 *
 * - Los perfiles con `juego_id` se agrupan por esa clave; nunca por nombre ni por appid, de
 *   modo que dos juegos homónimos de lanzadores distintos no se mezclan y dos externos con
 *   AppID 0 tampoco.
 * - Los que no tienen identidad acreditada van a un grupo aparte, **sin asociación**. No se
 *   les inventa un juego: se conservan, se pueden consultar y exportar, pero no se presentan
 *   como si supiéramos a qué juego pertenecen.
 * - El orden dentro de cada grupo es el de la colección (el histórico), sin reordenar ni
 *   escribir `order`.
 */
export function agruparPerfilesPorJuego(
  perfiles: ReadonlyArray<{ id: string; game_name: string; launcher?: string | null }>,
  claves: ReadonlyArray<string | null>,
  /**
   * Identidad estructurada de cada perfil, **por posición**. Si se pasa, el lanzador del
   * grupo sale de ella (la acredita Rust) y solo se recurre a `launcher` del perfil cuando
   * la identidad no lo dice — un perfil histórico sin asociación.
   */
  identidades: ReadonlyArray<import('./types').IdentidadDeJuego | null | undefined> = []
): GrupoDePerfiles[] {
  const porClave = new Map<string, GrupoDePerfiles>();
  const sinAsociacion: GrupoDePerfiles = {
    juego_id: null,
    nombre: 'Perfiles sin asociación',
    lanzador: null,
    indices: [],
    sinAsociacion: true,
  };

  perfiles.forEach((p, i) => {
    const clave = claves[i] ?? null;
    if (clave === null) {
      // Sin asociación no hay identidad que acredite el lanzador, así que se usa el que el
      // perfil **declara** (`launcher`, si consta). No se deduce del nombre ni se rellena.
      sinAsociacion.indices.push(i);
      sinAsociacion.lanzador ??= lanzadorDePerfil(p.launcher);
      return;
    }
    const existente = porClave.get(clave);
    if (existente) {
      existente.indices.push(i);
      return;
    }
    porClave.set(clave, {
      juego_id: clave,
      nombre: p.game_name,
      lanzador: lanzadorDeIdentidad(identidades[i]) ?? lanzadorDePerfil(p.launcher),
      indices: [i],
      sinAsociacion: false,
    });
  });

  // Alfabético por nombre de juego; el grupo de sin-asociación va siempre al final para que
  // no se confunda con un juego más.
  const grupos = [...porClave.values()].sort((a, b) =>
    a.nombre.localeCompare(b.nombre, 'es', { sensitivity: 'base' })
  );
  if (sinAsociacion.indices.length > 0) grupos.push(sinAsociacion);
  return grupos;
}
