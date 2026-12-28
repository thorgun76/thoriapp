import { useCallback, useEffect, useState } from 'react';
import { api } from '../lib/api';
import { registroDeMarcas } from './registroDeMarcas';
import { invalidarRecuentoDeBenchmarks, leerHistorialGlobal } from './recuentoDeBenchmarks';
import type { ContextoDeCaptura } from '../lib/api';
import type {
  Benchmark,
  FinishedLog,
  OrigenComando,
  RecordedSetup,
  ResultadoDeGuardado,
} from '../lib/types';

/**
 * ¿Son el mismo juego dos nombres?
 *
 * Se comparan normalizados (minúsculas, sin ruta ni extensión) porque el nombre del CSV
 * sale del propio fichero de MangoHud y el de la ficha puede traer formato distinto.
 */
export function MismoJuego(a: string, b: string): boolean {
  const norm = (s: string) =>
    s
      .trim()
      .toLowerCase()
      .replace(/\.[a-z0-9]+$/, '')
      .replace(/\.(x86_64|x86|exe|bin)$/, '');
  return norm(a) === norm(b);
}

/**
 * Aviso para el usuario sobre de dónde salió el comando registrado.
 *
 * Cada origen se dice como es: del historial no es «el de la grabación», y «sin comando» no
 * es lo mismo que «comando leído al guardar».
 */
function avisoDeOrigen(origen: OrigenComando): string {
  if (origen === 'instantanea') {
    return '';
  }
  if (origen === 'comando_actual') {
    return ' · Comando tomado del actual, no de la grabación';
  }
  if (origen === 'historico') {
    return ' · Comando tomado del historial del juego, no de esta grabación';
  }
  return ' · Sin comando registrado';
}

/**
 * ¿La configuración capturada por el observador pertenece a esta grabación?
 *
 * `RecordedSetup` viaja con el juego con el que se capturó. Si no lo trae (capturas
 * anteriores), no puede demostrar pertenencia y no gana a las demás fuentes: es preferible
 * quedarse sin comando que atribuir a una grabación el de otro juego.
 *
 * Si el CSV no trae nombre (viene «Desconocido»), tampoco hay base para afirmarlo.
 */
export function instantaneaDeEsteJuego(
  setup: RecordedSetup | null | undefined,
  grabacion: { appid: number; game_name: string },
  currentAppid?: number
): boolean {
  const conJuego = setup as (RecordedSetup & { appid?: number; gameName?: string }) | null | undefined;
  const appidCaptura = conJuego?.appid ?? 0;
  const nombreCaptura = conJuego?.gameName;
  // Sin ninguna identidad en la captura no se puede afirmar nada.
  if (appidCaptura === 0 && !(nombreCaptura && nombreCaptura !== 'Desconocido')) {
    return false;
  }
  return esElMismoJuegoQueLaFicha({
    appidGrabacion: grabacion.appid || 0,
    currentAppid: appidCaptura || currentAppid,
    nombreGrabacion: grabacion.game_name,
    nombreFicha: nombreCaptura,
  });
}

/**
 * Margen para considerar que una captura y una grabación son contemporáneas.
 *
 * MangoHud escribe el nombre del CSV con la hora de **inicio** de la grabación, y la captura
 * se toma al pulsar grabar. Los dos relojes son el mismo, así que la diferencia debería ser
 * de segundos; el margen solo cubre el redondeo del nombre (que no lleva milisegundos) y una
 * grabación larga vista desde el final. Pasado el margen, una captura **no** puede afirmar
 * nada sobre esa grabación: el usuario pudo cambiar el perfil mientras tanto.
 */
export const MARGEN_CONTEMPORANEO_MS = 60_000;

/**
 * ¿La captura de configuración es contemporánea a esta grabación?
 *
 * Coincidir en AppID o en nombre acredita **de qué juego** es una grabación, no **cuándo** se
 * grabó. Una grabación de hace tres días del juego que tengo abierto ahora no se hizo con la
 * configuración que tengo ahora, y atribuírsela sería inventar un dato (sección 14).
 *
 * - Sin `at` en la captura no hay evidencia temporal: no se afirma contemporaneidad.
 * - Con `at` y hora de grabación, la diferencia tiene que caber en el margen.
 * - Si la hora de la grabación no se puede leer, tampoco se afirma.
 *
 * Devuelve `false` en la duda. No es un error: significa «no puedo afirmarlo», y el llamante
 * deja la configuración en desconocido en vez de rellenarla por parecido.
 */
export function capturaContemporanea(
  // Solo se necesita la marca de tiempo: pedir un `RecordedSetup` completo obligaba a
  // inventar un `command` vacío solo para comprobar la fecha.
  setup: { at?: string } | null | undefined,
  horaGrabacion: string | undefined | null
): boolean {
  if (!setup?.at) return false;
  const tCaptura = Date.parse(setup.at);
  if (Number.isNaN(tCaptura)) return false;
  if (!horaGrabacion) return false;
  const tGrabacion = Date.parse(horaGrabacion);
  if (Number.isNaN(tGrabacion)) return false;
  return Math.abs(tGrabacion - tCaptura) <= MARGEN_CONTEMPORANEO_MS;
}

/**
 * Marca de tiempo de MangoHud que contiene un nombre de fichero.
 *
 * Los CSV se llaman `<juego>_<YYYY-MM-DD_HH-MM-SS>.csv` (y el resumen
 * `<juego>_<YYYY-MM-DD_HH-MM-SS>_summary.csv`). Se busca el patrón, no una posición fija: el
 * nombre del juego puede traer guiones y puntos. Sin coincidencia se devuelve `''`, que
 * `horaDeGrabacion` rechaza.
 */
export function nombreDelLog(ruta: string): string {
  const base = ruta.split(/[\\/]/).pop() ?? '';
  const m = /(\d{4}-\d{2}-\d{2}_\d{2}-\d{2}-\d{2})/.exec(base);
  return m ? m[1] : '';
}

/**
 * Hora de inicio de una grabación a partir del nombre del CSV (`YYYY-MM-DD_HH-MM-SS`).
 *
 * Devuelve `null` si el nombre no trae esa forma: mejor no afirmar nada que inventar una
 * fecha. Se lee como hora **local**, que es como la escribe MangoHud.
 */
export function horaDeGrabacion(log: Pick<FinishedLog, 'timestamp'>): string | null {
  // Dos formatos en juego, los dos leídos tal cual los escribe cada lado:
  // - `2026-11-23 15:10:13` — el `timestamp` del benchmark, tal como lo guarda Rust.
  // - `2026-11-23_15-10-13` — el nombre del CSV que escribe MangoHud.
  const m =
    /^(\d{4})-(\d{2})-(\d{2})[ _](\d{2})[:-](\d{2})[:-](\d{2})$/.exec(log.timestamp ?? '');
  if (!m) return null;
  const [, anio, mes, dia, hora, minuto, segundo] = m;
  const fecha = new Date(
    Number(anio),
    Number(mes) - 1,
    Number(dia),
    Number(hora),
    Number(minuto),
    Number(segundo)
  );
  return Number.isNaN(fecha.getTime()) ? null : fecha.toISOString();
}

/**
 * ¿La grabación es del juego que hay abierto en la ficha?
 *
 * Se decide con la evidencia de la grabación, no con la ficha abierta. Tener una ficha
 * abierta no acredita que una grabación sea de ese juego (C.1.B).
 *
 * - Si la grabación trae AppID, mandan los números: coinciden o no.
 * - Si trae AppID 0 (lo normal al analizar un CSV, porque MangoHud no escribe el AppID),
 *   solo el nombre puede decidirlo, y solo con dos nombres concretos. Un nombre vacío o
 *   «Desconocido» no afirma pertenencia.
 */
export function esElMismoJuegoQueLaFicha(datos: {
  appidGrabacion: number;
  currentAppid?: number;
  nombreGrabacion?: string;
  nombreFicha?: string;
}): boolean {
  const { appidGrabacion, currentAppid, nombreGrabacion, nombreFicha } = datos;
  if (appidGrabacion > 0) {
    return !!currentAppid && appidGrabacion === currentAppid;
  }
  const utilizable = (n?: string) => !!n && n.trim() !== '' && n !== 'Desconocido';
  if (!utilizable(nombreGrabacion) || !utilizable(nombreFicha)) {
    return false;
  }
  return MismoJuego(nombreGrabacion as string, nombreFicha as string);
}

/** Grabaciones que se conservan de cada juego. Debe coincidir con el backend. */
export const MAX_BENCHMARKS_PER_GAME = 10;

interface UseBenchmarksOptions {
  currentAppid?: number;
  currentGameName?: string;
  currentLaunchCommand?: string;
  /**
   * Comando configurado para el juego de una grabación que **no** es el que está abierto.
   *
   * Llegar a «Pruebas» desde la barra lateral no abre ningún juego; si el usuario graba
   * así, la grabación sí dice de qué juego es (el nombre, del propio fichero, y el AppID
   * cuando el logro lo trae) y Thoriapp puede recuperar el comando verdadero en vez de
   * guardar la prueba sin él.
   *
   * El AppID llega a 0 cuando el CSV no lo trae: el nombre es entonces la única identidad,
   * por eso se pasan las dos cosas. Devuelve `null` si no lo sabe; no se inventa nada.
   */
  comandoParaJuego?: (juego: { appid: number; gameName: string }) => Promise<string | null>;
  /**
   * Opciones de lanzamiento que Steam tiene configuradas para un juego.
   *
   * Se leen **al guardar** la prueba, no al grabar: Steam no deja saber cuándo cambió el
   * usuario el texto, así que la lectura más cercana a la grabación es la última hecha
   * antes de guardarla. Es lo que Steam tenía configurado, no prueba de lo que se ejecutó:
   * dato que dice con qué argumento se hizo la prueba (el comando del editor puede
   * perfectamente no haber llegado nunca a Steam).
   *
   * Devuelve `null` si no se pudo leer: entonces la prueba queda sin dato, no con `''`.
   *
   * Se pasa también el nombre porque el AppID de un CSV de MangoHud es 0: el backend
   * resuelve el juego por nombre contra la biblioteca de Steam.
   */
  steamParaJuego?: (juego: { appid: number; gameName: string }) => Promise<string | null>;
  /**
   * Contexto de captura para la instantánea histórica (subfase 5.2).
   *
   * Se pide **por juego de la grabación**, no «lo que haya abierto»: el CSV puede ser de un
   * juego distinto del que el usuario está configurando. Si la interfaz no puede decir que
   * el contexto es de ESE juego, devuelve `correspondeAlJuego: false` y la configuración se
   * registra como desconocida.
   *
   * Si no se pasa, la instantánea se guarda igual pero sin configuración: el hueco queda
   * visible como «desconocido», nunca relleno con datos de otro sitio.
   */
  contextoParaJuego?: (juego: {
    appid: number;
    gameName: string;
  }) => Promise<ContextoDeCaptura | null>;
  onNotify?: (message: string) => void;
}

/**
 * Las grabaciones de MangoHud: cargarlas, analizar un log nuevo y borrarlas.
 *
 * El backend conserva las últimas MAX_BENCHMARKS_PER_GAME grabaciones de cada juego, así
 * que aquí solo se mantiene la lista tal cual llega de Rust (de la más antigua a la más
 * reciente). El recorte no se replica aquí: si algún día cambia en Rust, cambia solo allí.
 */
export function useBenchmarks({
  currentAppid,
  currentGameName,
  currentLaunchCommand,
  comandoParaJuego,
  steamParaJuego,
  contextoParaJuego,
  onNotify,
}: UseBenchmarksOptions) {
  const [benchmarks, setBenchmarks] = useState<Benchmark[]>([]);
  const [analyzing, setAnalyzing] = useState(false);
  /**
   * Motivo por el que no se pudo leer el historial, o `null`.
   *
   * «No hay pruebas» y «no se pudieron leer las pruebas» son afirmaciones distintas: la
   * primera se pinta como una pantalla vacía; la segunda tiene que verse, porque debajo
   * hay un archivo con datos que no se han perdido.
   */
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async (): Promise<boolean> => {
    try {
      // `0` **no** es «no hay juego»: es un juego sin AppID de Steam, que es el caso de
      // todas las grabaciones de MangoHud (`analyze_mangohud_log_command` deja `appid` a 0 porque el CSV no
      // lo trae). Con `!currentAppid` la ventana de un juego sin AppID pedía el historial
      // **completo** y luego lo enseñaba sin filtrar; lo correcto es filtrar por nombre.
      // Solo `undefined` significa «no hay ningún juego abierto».
      const hayJuego = currentAppid !== undefined && currentAppid !== null;
      const list = hayJuego
        ? await api.loadBenchmarksForGame({ appid: currentAppid, gameName: currentGameName })
        : await leerHistorialGlobal();
      setBenchmarks(list);
      setError(null);
      // C.1.D.1.B: quien llama tiene que saber si el historial se refrescó de verdad. Antes
      // esta función se tragaba el error y un `try/catch` alrededor del `await` no veía
      // nada: un fallo de lectura se confundía con un refresco correcto.
      return true;
    } catch (e) {
      console.error('Error al cargar benchmarks:', e);
      setError(String(e));
      // Se conservan los registros ya cargados: lo que hay en pantalla es lo último que se
      // leyó bien, y borrarlo convertiría un fallo de lectura en «no hay pruebas».
      return false;
    }
  }, [currentAppid, currentGameName]);

  useEffect(() => {
    load();
  }, [load]);

  /**
   * Analiza el log de MangoHud y lo guarda.
   * `warmupSeconds` descarta los primeros segundos de la grabación (arranque y carga).
   *
   * Devuelve el **desenlace del guardado tal como lo decidió Rust** (`guardada`,
   * `duplicada`, `fuera_de_retencion`), o `null` si la ruta estaba vacía, si hubo un fallo
   * técnico o si el resultado no se reconoce. Los desenlaces de negocio no se convierten en
   * booleanos: quien llama necesita distinguirlos (C.1.D.1.B).
   */
  const analyze = useCallback(
    async (
      logPath: string,
      notes: string,
      warmupSeconds: number,
      /**
       * Configuración que había al grabar. Si no se pasa, se usa el comando actual; es lo
       * correcto cuando el usuario acaba de analizar el fichero a mano.
       */
      setup?: RecordedSetup | null,
      /**
       * Quién pidió el análisis (C1). Cambia **solo** a quién se le cuenta un fallo técnico:
       *
       * - `manual` (por defecto): el usuario está esperando, así que el fallo se avisa ya. Es
       *   el contrato de siempre y no se altera.
       * - `automatica`: el vigilante reintenta por su cuenta, así que un fallo reintentable
       *   no se anuncia aquí —se anunciaría en cada pasada—; al agotar los intentos, el
       *   vigilante emite un único aviso definitivo.
       *
       * Los desenlaces de negocio (`duplicada`, `fuera_de_retencion`) se avisan igual en
       * ambos orígenes: no son un reintento, son el resultado.
       */
      origen: 'manual' | 'automatica' = 'manual'
    ): Promise<ResultadoDeGuardado | null> => {
      if (!logPath.trim()) {
        onNotify?.('Ingresa la ruta del log de MangoHud');
        return null;
      }

      setAnalyzing(true);
      try {
        const benchmark = await api.analyzeMangohudLog(logPath, warmupSeconds);

        // C.1.D.1.B: aquí estaba el precheck `api.isLogAlreadySaved(logPath)` con su
        // retorno anticipado. Se retira del flujo porque había dos fuentes decidiendo lo
        // mismo y podían contradecirse: la autoridad es Rust. `save_benchmark` responde
        // `duplicada` cuando la ruta ya está guardada, y en ese caso **no** escribe, no
        // numera, no recorta y no anota la sesión. El comando de consulta del wrapper
        // sigue existiendo; simplemente ya no decide un guardado.

        // El log a veces no trae el nombre del juego: se usa el que tiene abierto la app.
        let gameName = benchmark.game_name;
        const knownName = currentGameName && currentGameName !== 'Desconocido';
        if ((!gameName || gameName === 'Desconocido') && knownName) {
          gameName = currentGameName;
        }

        // Comando registrado para ESTA grabación.
        //
        // Prioridad: la instantánea tomada al detectar la grabación (`setup.command`). Si
        // no hay instantánea, se usa el comando configurado ahora, que es lo único que se
        // sabe: puede no ser el de la grabación, pero es mejor que nada y la interfaz lo
        // etiqueta como «comando registrado», no como «comando ejecutado».
        //
        // Nunca se inventa `%command%`: ese texto significa «sin ajustes activos», así que
        // ponerlo por defecto convertiría «no lo sé» en «no había nada configurado», que
        // es justo el error que mostraba una prueba de Palworld con
        // `mesa_glthread=true game-performance mangohud %command%` como `%command%`.
        // Una instantánea **vacía no gana** a un comando conocido. `??` no servía: deja
        // pasar `''` (la instantánea se tomó con el perfil aún sin cargar, `rules` nulo,
        // o un juego sin reglas), y entonces se guardaba «sin comando» cuando la app sí
        // sabía cuál era. Ese hueco es exactamente el que después se pintaba como
        // `%command%`, dando a entender «sin ajustes» en una grabación que se hizo con
        // `mesa_glthread=true game-performance mangohud %command%`.
        // El AppID de la grabación es **el suyo**, no el de la ficha abierta (C.1.B). Antes
        // `currentAppid` iba primero, así que tener abierta una ficha bastaba para tratar la
        // grabación como si fuera de ese juego: se le pedía el comando a otro juego y, si
        // coincidía el número, se daba por del mismo. Una ficha abierta no acredita nada
        // sobre una grabación.
        //
        // Al analizar un CSV `benchmark.appid` viene a 0 (MangoHud no escribe el AppID), así
        // que lo normal es quedarse en 0 y resolver por nombre: es lo honesto.
        const appidGrabacion = benchmark.appid || 0;

        // La captura tomada al pulsar «grabar» solo vale si se tomó con el juego de ESTA
        // grabación. Antes tenía prioridad incondicional, así que una configuración
        // capturada con la ficha A abierta se guardaba como la de una grabación B: el texto
        // del comando viajaba, pero con él no viajaba el juego.
        //
        // Se decide con la misma regla que el resto de fuentes, no con una comprobación
        // aparte. Una captura antigua sin juego no puede demostrar pertenencia: no gana.
        // Además de la identidad, hace falta evidencia **temporal**: que la captura
        // corresponda a esta grabación y no a otra del mismo juego de hace días. Coincidir
        // en AppID acredita de qué juego es la grabación, no cuándo se hizo.
        //
        // La hora se toma del nombre del fichero, que es lo único que la grabación aporta
        // por sí misma. Si su nombre no trae fecha, `horaDeGrabacion` devuelve `null` y
        // ninguna captura se da por contemporánea.
        // La hora la aporta la propia grabación: `timestamp` viene del CSV analizado. Se
        // usa el nombre del fichero solo como respaldo, para grabaciones cuyo contenido no
        // traiga la marca (y así no se inventa una fecha cuando no la hay).
        const hora =
          horaDeGrabacion({ timestamp: benchmark.timestamp ?? '' }) ??
          horaDeGrabacion({ timestamp: nombreDelLog(logPath) });
        const contemporanea = capturaContemporanea(setup, hora);
        const deInstantanea =
          contemporanea && instantaneaDeEsteJuego(setup, benchmark, currentAppid)
            ? (setup?.command ?? '').trim()
            : '';
        // El comando del editor solo es un punto de partida si la grabación es de ese juego.
        // Antes se inicializaba siempre con él, así que con la ficha A abierta y una grabación
        // de B se conservaba el comando de A cuando no había forma de preguntar por el de B
        // (auditoría definitiva de C.1.B).
        let actual = '';

        // Si la grabación no es del juego abierto, el comando del editor no vale: se
        // pregunta por el juego real. Es lo que pasa al grabar desde «Pruebas» sin haber
        // abierto la ficha.
        //
        // Ojo con identificar ese juego: `benchmark.appid` viene **siempre a 0** al analizar
        // un CSV (MangoHud no escribe el AppID en el fichero). Así que la identidad real es
        // el nombre del juego, que sí viaja en los logros. Comparar solo por appid hacía
        // que esta recuperación no se ejecutara nunca.
        // ¿La grabación es del juego abierto? Se decide con la evidencia de la propia
        // grabación, nunca dando por hecho que lo es porque haya una ficha abierta:
        //
        // - Si la grabación trae AppID y hay ficha, mandan los números.
        // - Si la grabación trae AppID 0 (lo normal al analizar un CSV), solo el nombre
        //   puede decidirlo, y solo cuando ambos nombres son concretos. Sin nombre en la
        //   grabación, o con «Desconocido», no se afirma pertenencia.
        //
        // Un `false` no es un error: significa «no puedo afirmar que sea el mismo juego», y
        // eso lleva a preguntar por el juego real en vez de reutilizar el del editor.
        const mismoJuego = esElMismoJuegoQueLaFicha({
          appidGrabacion,
          currentAppid,
          nombreGrabacion: benchmark.game_name,
          nombreFicha: currentGameName,
        });

        // El comando del editor es lo que está configurado **ahora**. Para usarlo como
        // referencia de esta grabación hay que demostrar las dos cosas: que la grabación es
        // del juego abierto y que es **de este momento**. Antes bastaba lo primero, así que
        // una grabación vieja del juego que tengo abierto se guardaba con la configuración
        // que tengo puesta hoy: un dato inventado (sección 14).
        //
        // El margen se aplica igual que a la instantánea. Si la grabación no es del juego
        // abierto, o no hay evidencia temporal, se pregunta por el juego real: lo que
        // devuelve el backend sale del **historial de pruebas** y se marca como `historico`,
        // no como evidencia contemporánea (C.1.B, auditoría externa).
        // «Ahora» es el instante en que se guarda: es lo que se compara con la hora de la
        // grabación. Comparar la grabación consigo misma daba siempre `true` y dejaba el
        // comando actual atribuyéndose a grabaciones de hace días.
        const esDeAhora = capturaContemporanea({ at: new Date().toISOString() }, hora);
        if (mismoJuego && esDeAhora) {
          actual = (currentLaunchCommand ?? '').trim();
        }

        let vinoDelHistorial = false;
        if (!deInstantanea && !mismoJuego && comandoParaJuego) {
          try {
            actual = (
              (await comandoParaJuego({
                appid: appidGrabacion,
                gameName: benchmark.game_name,
              })) ?? ''
            ).trim();
            vinoDelHistorial = actual !== '';
          } catch {
            actual = '';
          }
        }

        const comandoRegistrado = deInstantanea || actual;
        // De dónde salió el texto, para el registro de la grabación. Sin esto, cuando una
        // prueba sale con `%command%` no hay forma de saber si fue porque de verdad no
        // había ajustes o porque el dato se perdió por el camino.
        const origenComando: OrigenComando = deInstantanea
          ? 'instantanea'
          : !actual
            ? 'desconocido'
            : vinoDelHistorial
              ? 'historico'
              : 'comando_actual';

        // Lo que Steam tiene configurado. El CSV no trae AppID, así que aquí solo se puede
        // preguntar por el juego de la grabación cuando ese AppID se conoce por la propia
        // grabación; **no** se usa el de la ficha abierta (C.1.B).
        //
        // La lectura que de verdad importa la hace el backend al guardar, por el AppID
        // **acreditado** en ese momento (`save_benchmark_con`), que es el único que puede
        // demostrar a qué juego pertenece. Esta llamada es una comodidad para cuando el
        // AppID ya viene resuelto; si no lo viene, se manda 0 y el backend decide.
        //
        // Si la lectura falla, la prueba se guarda sin dato: `null` no es `''`.
        let steamCommand: string | null = null;
        try {
          steamCommand = steamParaJuego
            ? await steamParaJuego({ appid: appidGrabacion, gameName })
            : await api
                .steamLaunchOptionsParaJuego({ appid: appidGrabacion, gameName })
                .then((o: { opciones: string } | null) => o?.opciones ?? null);
        } catch {
          steamCommand = null;
        }

        // Contexto de configuración para la instantánea. Un fallo aquí no impide
        // la prueba: la instantánea queda con la configuración en desconocido, que es un
        // estado que la interfaz sabe mostrar.
        // `contextoParaJuego` reconstruye la configuración **vigente** del juego. Igual que
        // el comando del editor, solo describe a esta grabación si es del juego abierto y de
        // ahora. Sin esa evidencia se pasa `null`, y Rust registra la configuración como
        // desconocida: pasar `setup = null` no basta, porque el contexto se reconstruiría
        // después desde el estado actual.
        let contexto: ContextoDeCaptura | null = null;
        if (mismoJuego && esDeAhora) {
          try {
            contexto = contextoParaJuego
              ? await contextoParaJuego({ appid: appidGrabacion, gameName: benchmark.game_name })
              : null;
          } catch {
            contexto = null;
          }
        }

        // Pista para el observador de sesiones: el juego del que trata esta grabación. No
        // es evidencia de identidad —el AppID del CSV no existe—, solo dice qué juego
        // acaba de grabarse, para poder ponerle nombre a una sesión sin identificar.
        // Un fallo aquí no puede impedir guardar la prueba.
        try {
          await api.fijarPistaDeJuego(benchmark.game_name ?? gameName ?? null);
        } catch {
          // Sin pista el backend sigue funcionando; solo pierde ese desempate.
        }

        const resultado = await api.saveBenchmark({
          benchmark,
          profileId: '',
          gameName,
          appid: appidGrabacion,
          launchCommand: comandoRegistrado,
          origenComando,
          steamCommand,
          notes: notes || null,
          contexto,
        }).catch(e => {
          // Un rechazo de transporte no acredita que Rust no haya escrito.
          invalidarRecuentoDeBenchmarks();
          throw e;
        });

        // Una grabación con desenlace definitivo queda marcada como conocida, **también**
        // cuando se analizó a mano. El marcado lo hace siempre `registroDeMarcas`: único
        // responsable para manual y automático. Antes marcaban los dos, así que una
        // grabación recogida sola podía marcarse dos veces, y un fallo de marcado manual no
        // entraba en la lista de pendientes de la recogida automática.
        //
        // Es un paso **posterior** al guardado: un fallo al marcar no lo invalida ni lo
        // convierte en fallo técnico. La ruta queda pendiente y se reintenta sin volver a
        // analizar; el desenlace se devuelve tal cual.
        if (
          resultado.estado === 'guardada' ||
          resultado.estado === 'duplicada' ||
          resultado.estado === 'fuera_de_retencion'
        ) {
          const marcada = await registroDeMarcas.marcar(logPath);
          if (!marcada) {
            // Aviso **una sola vez** por ruta. El enunciado depende del desenlace real: decir
            // «se guardó» de una duplicada o de una que quedó fuera de retención sería
            // anunciar un guardado que no ocurrió (C4). En ningún caso se insinúa que haya
            // pasado algo en disco: lo único acreditable es que falta la marca.
            if (!registroDeMarcas.yaAvisada(logPath)) {
              registroDeMarcas.marcarAvisada(logPath);
              console.warn('[benchmark] la marca de la grabación quedó pendiente:', logPath);
              const segunDesenlace =
                resultado.estado === 'guardada'
                  ? 'La grabación se guardó, pero no se pudo recordar en el registro'
                  : resultado.estado === 'duplicada'
                    ? 'La grabación ya existía, pero no se pudo recordar en el registro'
                    : 'La grabación no se incorporó al historial y no se pudo recordar en el registro';
              onNotify?.(`${segunDesenlace}: se reintentará sin volver a analizarla.`);
            }
          }
        }

        // C.1.D.1.B: el desenlace lo decide Rust. Aquí solo se traduce a un mensaje; no se
        // deduce nada de la lista local (antes se anunciaba una expulsión por
        // `benchmarks.length >= MAX_BENCHMARKS_PER_GAME`, que era una suposición: la lista
        // puede venir filtrada por juego, desactualizada o ya recortada al leer).
        switch (resultado.estado) {
          case 'guardada': {
            // El registro definitivo es el que persistió el backend, no el que envió React:
            // Rust puede recuperar el comando de la foto de sesión (C.1.B).
            const grabacion = resultado.grabacion;
            const comandoFinal = (grabacion.launch_command ?? '').trim();
            const origenFinal: OrigenComando =
              grabacion.origen_comando ?? (comandoFinal ? origenComando : 'desconocido');
            const avisoOrigen = avisoDeOrigen(origenFinal);

            // Se dice de dónde salió el comando cuando no fue de la instantánea: es la
            // diferencia entre «esta prueba se grabó así» y «el comando se leyó al guardar».
            if (origenFinal !== 'instantanea') {
              console.info(
                `[benchmark] comando registrado desde ${origenFinal}: "${comandoFinal}"`
              );
            }

            // El número lo asigna Rust y puede no existir en grabaciones antiguas: no se
            // inventa uno ni se cuenta desde la lista.
            const numero = grabacion.number ?? null;
            let mensaje =
              numero === null ? '✓ Grabación guardada.' : `✓ Grabación guardada como Prueba ${numero}.`;

            // Las expulsiones son las **reales** de su propia clave, tal como las devolvió
            // Rust. N sale de `expulsadas.length`, nunca de un contador local.
            const expulsadas = resultado.expulsadas.length;
            if (expulsadas === 1) {
              mensaje += ' Se retiró una grabación antigua del historial.';
            } else if (expulsadas > 1) {
              mensaje += ` Se retiraron ${expulsadas} grabaciones antiguas del historial.`;
            }
            onNotify?.(`${mensaje}${avisoOrigen}`);

            // El refresco es un paso **posterior** a una persistencia ya confirmada. Si
            // falla, la grabación sigue guardada: no puede convertirse en un guardado
            // fallido ni en `null`.
            invalidarRecuentoDeBenchmarks();
            const refrescado = await load();
            if (!refrescado) {
              onNotify?.('Grabación guardada, pero no se pudo actualizar el historial.');
            }
            return resultado;
          }
          case 'duplicada': {
            // No se escribió nada: ni confirmación de guardado ni aviso de origen.
            const numero = resultado.existente.number ?? null;
            onNotify?.(
              numero === null
                ? 'Esta grabación ya está guardada en el historial.'
                : `Esta grabación ya está guardada como Prueba ${numero}.`
            );
            return resultado;
          }
          case 'fuera_de_retencion':
            // Válida, pero su fecha la deja fuera de las más recientes. No se escribió nada.
            onNotify?.(
              'No se guardó: queda fuera de las grabaciones más recientes de este juego.'
            );
            return resultado;
          default:
            // Un estado que esta versión no conoce no se puede presentar como guardado ni
            // como error de negocio: queda sin confirmar.
            onNotify?.('No se pudo confirmar el resultado del guardado.');
            return null;
        }
      } catch (e) {
        // Fallo técnico (rechazo del IPC o de un paso previo): no hay grabación confirmada.
        // En la recogida automática no se anuncia: el vigilante lo reintenta y solo avisa
        // cuando agota los intentos, para no repetir el mismo aviso cada 5 s (C1).
        if (origen === 'manual') onNotify?.(`No se pudo guardar la grabación: ${e}`);
        return null;
      } finally {
        setAnalyzing(false);
      }
    },
    // `benchmarks` sale: el mensaje ya no se construye con la lista local, sino con lo que
    // devolvió Rust (`expulsadas` y `total_tras_guardar`). `contextoParaJuego` entra: se
    // usaba dentro del cuerpo y faltaba, así que el callback podía quedarse con una versión
    // vieja del preparador de la instantánea.
    [
      currentAppid,
      currentGameName,
      currentLaunchCommand,
      comandoParaJuego,
      steamParaJuego,
      contextoParaJuego,
      load,
      onNotify,
    ]
  );

  const remove = useCallback(
    async (id: string) => {
      try {
        await api.deleteBenchmark(id).finally(invalidarRecuentoDeBenchmarks);
        onNotify?.('✓ Benchmark eliminado');
        await load();
      } catch (e) {
        onNotify?.(`❌ Error al eliminar: ${e}`);
      }
    },
    [load, onNotify]
  );

  const removeAll = useCallback(async () => {
    try {
      await api.deleteAllBenchmarks().finally(invalidarRecuentoDeBenchmarks);
      onNotify?.(`✓ Se eliminaron ${benchmarks.length} benchmarks`);
      await load();
      // C.1.D.1.A: el borrado de benchmarks **no** toca las comparaciones guardadas, así
      // que aquí no hay nada que refrescar en «Mis pruebas». Antes se avisaba de un cambio
      // que ya no ocurre, y eso hacía recargar una lista que sigue igual.
    } catch (e) {
      onNotify?.(`❌ Error al eliminar: ${e}`);
    }
  }, [benchmarks.length, load, onNotify]);

  /**
   * Borra **solo** el historial del juego abierto.
   *
   * `removeAll` vacía la lista entera, que desde la ficha de un juego se llevaría por
   * delante las pruebas de todos los demás. Aquí se pide al backend que filtre por juego.
   */
  const removeAllForGame = useCallback(async () => {
    if (!currentAppid && !currentGameName) return;
    try {
      const borradas = await api.deleteBenchmarksForGame({
        appid: currentAppid ?? 0,
        gameName: currentGameName ?? '',
      }).finally(invalidarRecuentoDeBenchmarks);
      onNotify?.(
        borradas ? `✓ Se eliminaron ${borradas} pruebas de este juego` : 'No había pruebas que borrar'
      );
      await load();
      // C.1.D.1.A: igual que en `removeAll`, el borrado no modifica las comparaciones
      // guardadas, así que no se notifica un cambio que no ha ocurrido.
    } catch (e) {
      onNotify?.(`❌ Error al eliminar: ${e}`);
    }
  }, [currentAppid, currentGameName, load, onNotify]);

  return { benchmarks, analyzing, load, analyze, remove, removeAll, removeAllForGame, error };
}
