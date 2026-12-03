import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../lib/api';
import type { FinishedLog, RecordedSetup, ResultadoDeGuardado } from '../lib/types';
import { registroDeMarcas, clasificarFallo, type MotivoDeSuspension } from './registroDeMarcas';

/** Cada cuánto se mira la carpeta de logs mientras la recogida automática está activa. */
export const POLL_MS = 5000;

/**
 * Intentos por grabación antes de dejarla para más tarde.
 *
 * Un fallo técnico (CSV a medio escribir, lectura que falla) puede resolverse solo, así que
 * se reintenta; pero reintentar para siempre cada 5 s llenaría la pantalla de avisos. Al
 * agotar los intentos la grabación **no** se marca como procesada: sigue ahí para que el
 * usuario la recoja a mano o para un intento posterior, y no se vuelve a avisar de ella.
 */
export const MAX_INTENTOS = 3;

export type DesenlaceAutomatico = ResultadoDeGuardado['estado'];

/**
 * Qué clase de desenlace es este, según el estado que devolvió Rust.
 *
 * `terminal` = el historial ya decidió sobre esta ruta (guardada, duplicada o fuera de
 * retención): se marca como conocida para no repetirla cada 5 s.
 * `transitorio` = fallo técnico o resultado desconocido: no se marca, se puede reintentar.
 *
 * No se inspecciona el texto del error: se usa el estado tipado, para no depender de cómo
 * esté redactado el mensaje.
 */
export function esDesenlaceTerminal(
  resultado: ResultadoDeGuardado | null
): resultado is ResultadoDeGuardado {
  if (!resultado) return false;
  switch (resultado.estado) {
    case 'guardada':
    case 'duplicada':
    case 'fuera_de_retencion':
      return true;
    default:
      return false;
  }
}

// La clasificación de fallos y el prefijo viven en `registroDeMarcas`: el marcado y el
// sondeo tienen que decidir con el **mismo** contrato, no con dos copias que pueden divergir.
// Se reexportan para no romper a quien ya importaba desde aquí.
export { PREFIJO_FALLO_REGISTRO, clasificarFallo } from './registroDeMarcas';

interface UseLogWatcherOptions {
  /** Carpeta donde MangoHud escribe los CSV. */
  folder: string | null;
  /**
   * Se llama con cada grabación nueva cuyo desenlace fue terminal. `desenlace` distingue el
   * guardado real de un duplicado o de una expulsión por retención: no se anuncia como
   * nueva lo que no se ha guardado ahora.
   */
  onFound?: (log: FinishedLog, desenlace: DesenlaceAutomatico) => void;
  /** Se llama con el motivo de un problema, ya redactado para el usuario. */
  onError?: (message: string, opciones?: { definitivo?: boolean }) => void;
  /**
   * El registro de grabaciones no se puede usar: hay que dejar de sondear. Es distinto de un
   * fallo de carpeta, que solo afecta a esa pasada.
   */
  /**
   * La recogida deja de sondear. El motivo no es un detalle: una marca pendiente se
   * recupera escribiendo y una lectura o un registro corrupto no se arreglan escribiendo,
   * así que la interfaz no puede tratarlos igual (C3).
   */
  onSuspender?: (motivo: MotivoDeSuspension) => void;
  /** Ya se sabe que el registro está roto: no se sondea, solo se reintentan marcas. */
  estadoGlobalRoto?: boolean;
  /** Se recuperaron marcas que estaban pendientes (para avisarlo, una sola vez). */
  onMarcasRecuperadas?: (rutas: string[]) => void;
  /** El registro volvió a aceptar escrituras: la recogida automática puede reanudarse. */
  /**
   * La recogida puede volver a sondear. Solo se emite con motivo `escritura`, y solo cuando
   * la marca pendiente se ha **persistido** de verdad: una lectura correcta no reanuda.
   */
  onReanudar?: (motivo: MotivoDeSuspension) => void;
  /**
   * Habilita el sondeo. Lo decide Rust: si viene `false`, no se sondea aunque el hook esté
   * montado. El montaje ya no depende de que el usuario esté mirando una pantalla concreta.
   */
  enabled?: boolean;
  /**
   * Analiza y guarda una grabación. Devuelve el desenlace tal como lo decidió Rust, o
   * `null` si hubo un fallo técnico.
   *
   * Se inyecta para poder probar el hook sin Tauri y para que el guardado siga viviendo en
   * `useBenchmarks`: este hook decide *cuándo* intervenir, no *cómo* se guarda.
   */
  process: (
    log: FinishedLog,
    setup: RecordedSetup | null
  ) => Promise<ResultadoDeGuardado | null>;
  /**
   * Lee la configuración actual (comando, perfil, duración) **en el momento de detectar la
   * grabación**, no antes: lo que se guarda debe ser lo que estaba puesto al jugar.
   */
  captureSetup?: () => RecordedSetup | null;
}

/**
 * Vigila la carpeta de MangoHud y analiza sola las grabaciones que aparecen.
 *
 * El usuario graba como siempre: pulsa `Shift+F2`. Aquí no se arranca ninguna grabación ni
 * se toca la configuración de MangoHud; solo se mira la carpeta para no tener que buscar el
 * fichero a mano.
 *
 * Una grabación solo se da por terminada cuando MangoHud escribió su `_summary.csv`. Los
 * CSV sin summary (grabaciones cortadas al cerrar el juego) se ignoran: darlos por buenos
 * dejaría la grabación sin recoger para siempre, porque su ruta quedaría marcada.
 *
 * Solo se procesa lo que Rust presenta como **nuevo**: el registro de rutas conocidas vive
 * en disco, así que reiniciar la app no vuelve a analizar ni a duplicar el historial.
 */
export function useLogWatcher({
  folder,
  onFound,
  onError,
  enabled = true,
  process,
  captureSetup,
  onSuspender,
  estadoGlobalRoto = false,
  onMarcasRecuperadas,
  onReanudar,
}: UseLogWatcherOptions) {
  const [lastFound, setLastFound] = useState<FinishedLog | null>(null);
  const [checking, setChecking] = useState(false);

  // En refs para que el temporizador no se reinicie en cada render ni capture una versión
  // vieja del callback.
  const processRef = useRef(process);
  processRef.current = process;
  const onFoundRef = useRef(onFound);
  onFoundRef.current = onFound;
  const onErrorRef = useRef(onError);
  onErrorRef.current = onError;
  const onSuspenderRef = useRef(onSuspender);
  onSuspenderRef.current = onSuspender;
  const captureSetupRef = useRef(captureSetup);
  captureSetupRef.current = captureSetup;

  // Avisos ya emitidos en esta sesión del hook, para no inundar la pantalla. El sondeo se
  // repite cada 5 s: un fallo que persiste no puede convertirse en un aviso cada 5 s.
  const avisoSuspensionRef = useRef(false);
  const avisoCarpetaRef = useRef(false);

  const onReanudarRef = useRef(onReanudar);
  onReanudarRef.current = onReanudar;
  const onMarcasRecuperadasRef = useRef(onMarcasRecuperadas);
  onMarcasRecuperadasRef.current = onMarcasRecuperadas;

  /**
   * Aviso de suspensión **una sola vez** por suspensión.
   *
   * No se afirma qué pasó con el disco: no hay forma de acreditarlo desde aquí, y decir «no se
   * ha modificado nada» cuando el fallo puede ser justamente de escritura sería falso (C4).
   */
  const avisarSuspension = useCallback((motivo: MotivoDeSuspension) => {
    if (avisoSuspensionRef.current) return;
    avisoSuspensionRef.current = true;
    onErrorRef.current?.(
      motivo === 'lectura'
        ? 'La recogida automática se ha detenido: no se pudo leer el registro de ' +
          'grabaciones. Puedes seguir analizando a mano.'
        : 'La recogida automática está en pausa: no se pudo registrar una grabación. Se ' +
          'reintentará; puedes seguir analizando a mano.'
    );
  }, []);

  /**
   * Generación del ciclo de vida del sondeo.
   *
   * Se incrementa cada vez que cambia la carpeta **o** se deshabilita la recogida. Una pasada
   * guarda la generación con la que empezó y, antes de cada paso nuevo, comprueba que sigue
   * siendo la vigente. Comparar solo el texto de la carpeta no bastaba: una secuencia
   * A → B → A devolvía el mismo texto y la pasada antigua de A seguía como si nada.
   *
   * No se cancela nada ya iniciado (una escritura de Rust no se puede abortar de forma
   * honesta): sus resultados terminales se conservan y se marcan.
   */
  const generacionRef = useRef(0);
  const enabledRef = useRef(enabled);
  const carpetaRef = useRef(folder);

  // Una sola pasada en vuelo. Si una tarda más que el intervalo, la siguiente no se
  // solapa: dos pasadas a la vez analizarían la misma grabación dos veces.
  const busy = useRef(false);
  // Intentos por ruta **en esta sesión**.
  const intentosRef = useRef<Map<string, number>>(new Map());
  // Rutas cuyo aviso ya se dio, para no repetirlo cada 5 s.
  const avisadoRef = useRef<Set<string>>(new Set());
  // Las marcas pendientes **no** se guardan aquí: viven en `registroDeMarcas`, que es el
  // único responsable del marcado y sobrevive a navegar, a cambiar de carpeta y a desactivar.
  // Duplicarlas era lo que hacía que el reintento del sondeo y el del guardado compartido
  // fueran dos mecanismos distintos con dos listas distintas.

  const checkNow = useCallback(async (): Promise<FinishedLog[]> => {
    // La generación se captura **antes** de cualquier espera. Es la foto de la autorización
    // que el usuario tenía al pedir esta pasada; si mientras se espera cambia la carpeta o
    // se apaga la recogida, `generacionRef` avanza y esta pasada deja de estar vigente (C5).
    const generacion = generacionRef.current;
    const vigente = () => generacionRef.current === generacion;

    // La recuperación de marcas pendientes va **primero** y **no** depende de la autorización
    // para recoger: mientras haya una marca pendiente el registro está incompleto, así que
    // habría que reintentarla incluso con la recogida apagada **o sin carpeta vigilada**
    // (C2). Es el mismo mecanismo que usa el guardado manual (`registroDeMarcas`), no una
    // copia.
    if (registroDeMarcas.hayPendientes) {
      const hechas = await registroDeMarcas.reintentarPendientes();
      if (hechas.length) onMarcasRecuperadasRef.current?.(hechas);
      // Si sigue pendiente, el registro no acepta escrituras: **no** se recoge nada nuevo,
      // aunque la lectura funcione. Una lectura correcta no acredita la escritura.
      if (registroDeMarcas.hayPendientes) {
        onSuspenderRef.current?.('escritura');
        avisarSuspension('escritura');
        return [];
      }
      // Recuperada **por escritura**: ahora sí se levanta la suspensión por marca pendiente.
      // La de un registro corrupto la decide Rust y no se toca aquí.
      avisoSuspensionRef.current = false;
      onReanudarRef.current?.('escritura');
      // La recuperación pudo consumir toda la autorización: la carpeta cambió o la recogida
      // se apagó mientras se esperaba. Entonces esta pasada muere aquí, sin analizar nada y
      // **sin** haber cancelado la pasada en curso de la carpeta nueva (C5).
      if (!vigente()) return [];
    }

    // Autorización vigente **después** de la espera: ni carpeta, ni apagada, ni con un estado
    // global roto. `checkNow` puede llamarse a mano (botón «revisar ahora»).
    if (!folder || !enabled || estadoGlobalRoto) return [];

    // Una sola pasada en vuelo: si la anterior sigue esperando a Rust, esta sale sin hacer
    // nada. Ese es el caso normal cuando un análisis tarda más que el intervalo.
    if (busy.current) return [];

    busy.current = true;
    setChecking(true);
    const procesadas: FinishedLog[] = [];
    try {
      if (!vigente()) return [];

      const nuevas = await api.scanNewMangohudLogs(folder);

      // Desactivada o cambiada de carpeta mientras se enumeraba: esta lista ya no describe
      // la recogida vigente. Se descarta sin analizar ni marcar nada.
      if (!vigente()) return [];

      // La carpeta se pudo enumerar: si antes había fallado, se rearma el aviso para que un
      // fallo futuro vuelva a contarse una vez.
      avisoCarpetaRef.current = false;

      // Una ruta con desenlace terminal y marca pendiente no se vuelve a analizar: ya se
      // decidió sobre ella, solo falta persistir la marca.
      const pendientes = nuevas.filter(
        (l) =>
          // Ya tiene desenlace terminal: su marca se escribió (o está pendiente de
          // escribirse). Reaparecer en la lista de «nuevas» solo significa que la marca no
          // se ha escrito todavía; volver a analizarla sería analizar dos veces la misma
          // grabación y guardarla otra vez (lo que además choca con `duplicada`).
          !registroDeMarcas.yaMarcada(l.path) &&
          !registroDeMarcas.rutasPendientes.includes(l.path) &&
          (intentosRef.current.get(l.path) ?? 0) < MAX_INTENTOS
      );
      // Una sola foto por pasada: todas las grabaciones recogidas ahora comparten el estado
      // actual de la app.
      const setup = captureSetupRef.current?.() ?? null;

      for (const log of pendientes) {
        // Antes de cada nuevo candidato se comprueba que la autorización sigue vigente: la
        // recogida pudo apagarse o cambiar de carpeta a mitad del lote. La operación ya
        // iniciada sí termina.
        if (!vigente()) break;

        // Y que el registro siga sano. Si la marca de la candidata anterior quedó pendiente,
        // aquí se corta el lote: seguir analizaría grabaciones sobre un registro que ya se
        // sabe que no acepta escrituras (B1).
        if (registroDeMarcas.hayPendientes) {
          onSuspenderRef.current?.('escritura');
          avisarSuspension('escritura');
          break;
        }

        const resultado = await processRef.current(log, setup);

        if (esDesenlaceTerminal(resultado)) {
          // El desenlace ya es definitivo: se cuenta y se anuncia **aunque** la marca falle.
          // Lo que falla es recordarlo, no el guardado.
          procesadas.push(log);
          setLastFound(log);
          onFoundRef.current?.(log, resultado.estado);

          // El marcado lo hace el flujo de guardado compartido (`useBenchmarks`).
          // `marcar` es idempotente: si esa ruta ya se marcó, aquí no se repite la escritura
          // y no hay dos intentos por desenlace (B2/B3). Si nadie la marcó —un `process`
          // inyectado que no guarda— se marca aquí, para que una grabación terminal no
          // vuelva a analizarse en la pasada siguiente.
          intentosRef.current.delete(log.path);
          if (!registroDeMarcas.yaMarcada(log.path) && !registroDeMarcas.hayPendientes) {
            await registroDeMarcas.marcar(log.path);
          }
          if (registroDeMarcas.rutasPendientes.includes(log.path)) {
            onSuspenderRef.current?.('escritura');
            avisarSuspension('escritura');
            break;
          }
        } else {
          const intentos = (intentosRef.current.get(log.path) ?? 0) + 1;
          intentosRef.current.set(log.path, intentos);
          if (intentos >= MAX_INTENTOS && !avisadoRef.current.has(log.path)) {
            // Se avisa **una sola vez** y se deja de reintentar sola.
            avisadoRef.current.add(log.path);
            onErrorRef.current?.(
              `No se pudo recoger "${log.program} · ${log.timestamp}". ` +
                'Sigue en la carpeta: puedes analizarla a mano cuando quieras.',
              { definitivo: true }
            );
          }
        }
      }
    } catch (e) {
      // Fallo al enumerar. Si es del **registro** (no de la carpeta), es global: no se puede
      // acreditar qué está ya recogido, así que se suspende el sondeo automático. Se
      // distingue por el contrato tipado que devuelve Rust, no por el texto.
      const fallo = clasificarFallo(e);
      if (fallo === 'registro') {
        // Es la **lectura** la que falla: ninguna marca puede acreditarlo, y persistir una
        // marca no demuestra que el registro vuelva a leerse. Se suspende con ese motivo para
        // que no se reanude como si fuera un problema de escritura (C3).
        onSuspenderRef.current?.('lectura');
        avisarSuspension('lectura');
      } else {
        // Fallo de **carpeta**: es individual y transitorio (la carpeta puede no existir
        // todavía o estar a medio montar). Se avisa una vez, no en cada pasada de 5 s.
        if (!avisoCarpetaRef.current) {
          avisoCarpetaRef.current = true;
          onErrorRef.current?.(
            `No se pudo revisar la carpeta de grabaciones: ${e}. Se seguirá intentando.`
          );
        }
      }
    } finally {
      busy.current = false;
      setChecking(false);
    }
    return procesadas;
  }, [folder, enabled, estadoGlobalRoto]);

  // Cambiar de carpeta o deshabilitar invalida la pasada en curso: su generación deja de ser
  // la vigente. Los intentos y avisos de la carpeta anterior tampoco describen a la nueva.
  useEffect(() => {
    generacionRef.current += 1;
    enabledRef.current = enabled;
    carpetaRef.current = folder;
    intentosRef.current.clear();
    avisadoRef.current.clear();
  }, [folder, enabled]);

  /**
   * Cambia **solo** cuando cambia el número de marcas pendientes.
   *
   * Es lo que rearma el efecto del intervalo cuando no hay carpeta y una marca pendiente nace
   * **después** de que el efecto se haya ejecutado: sin esto el efecto no volvería a evaluarse
   * nunca y la marca se quedaría pendiente para siempre aunque la escritura volviera a
   * funcionar.
   *
   * No es un temporizador ni una capa nueva: se apoya en el aviso que `registroDeMarcas` ya
   * tenía (`suscribir`). Se cuenta **el tamaño pendiente**, no el número de avisos: el propio
   * `checkNow` provoca avisos (suspender, reanudar) y rearmarse con cualquiera de ellos
   * reinstalaba el intervalo en bucle, llamando a `checkNow` sin descanso.
   */
  const [rearme, setRearme] = useState(0);
  useEffect(
    () =>
      registroDeMarcas.suscribir(() => {
        const pendientes = registroDeMarcas.rutasPendientes.length;
        setRearme((anterior) => (anterior === pendientes ? anterior : pendientes));
      }),
    []
  );

  useEffect(() => {
    // No se exige carpeta: con una marca pendiente hay que reintentar aunque no haya carpeta
    // vigilada (C2). No se analiza nada sin carpeta porque `checkNow` sale en cuanto falta la
    // autorización para recoger; lo único que puede correr es la recuperación de la marca.
    //
    // El intervalo corre también con la recogida **apagada o suspendida**: no es para
    // analizar nada nuevo, sino para que se reintente una marca pendiente. Antes el intervalo
    // se cancelaba al suspender, así que la recuperación no volvía a intentarse nunca y la
    // recogida quedaba parada para siempre.
    //
    // Con una excepción: con un estado global roto confirmado por Rust no se insiste, para
    // no repetir una escritura sobre un registro que el backend ya declaró inservible.
    if (!enabled && estadoGlobalRoto) return;
    // Con carpeta siempre se sondea. Sin carpeta solo merece la pena si hay una marca
    // pendiente que reintentar; si no, no se establece ningún temporizador y no hay IPC.
    //
    // Pero `hayPendientes` **no** puede ser una dependencia del efecto: la marca puede nacer
    // después de que el efecto se ejecute (un guardado manual con la recogida apagada o sin
    // carpeta), y entonces un efecto ya montado no se volvería a evaluar nunca. El registro
    // avisa al añadir una pendiente, y ese aviso es lo que rearma el efecto. Se usa el aviso
    // que ya existe (`registroDeMarcas.suscribir`), no un temporizador nuevo.
    if (!folder && !registroDeMarcas.hayPendientes) return;
    // Una pasada al empezar: si grabaste y luego abriste la app, se recoge sin esperar al
    // primer intervalo.
    void checkNow();
    const id = setInterval(() => void checkNow(), POLL_MS);
    return () => clearInterval(id);
  }, [folder, enabled, estadoGlobalRoto, checkNow, rearme]);

  return { checkNow, lastFound, checking };
}
