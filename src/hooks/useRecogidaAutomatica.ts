import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../lib/api';
import { useLogWatcher, type DesenlaceAutomatico } from './useLogWatcher';
import { registroDeMarcas } from './registroDeMarcas';
import type { EstadoDeRecogida, FinishedLog, RecordedSetup, ResultadoDeGuardado } from '../lib/types';

/**
 * Clave heredada de `localStorage` (versiones anteriores a C.1.D.1.C).
 *
 * Solo se usa **una vez**, para no perder la elección de quien ya había configurado la
 * recogida. A partir de ahí la preferencia vive en Rust (`watch_state.json`).
 *
 * `localStorage` **sí** distinguía ausencia de apagado explícito: sin clave devuelve `null` y
 * un apagado se guardaba como `'0'` (lo lee `preferenciaHeredada`). El motivo de mover la
 * preferencia a Rust no es que faltara esa distinción, sino que el estado debe vivir junto al
 * resto del registro vigilado: es Rust quien decide si se sondea, y la app no puede gobernar
 * esa decisión desde una clave del navegador.
 */
export const AUTO_RECOGER_KEY = 'mangohud_auto_recoger';

/**
 * Lee la preferencia heredada. `null` = no hay clave, es decir, el usuario nunca decidió.
 *
 * Cualquier otro valor que no sea `'0'` se interpreta como «activado»: la clave solo
 * guardaba `'1'`/`'0'`, y tratar un valor raro como «apagado» apagaría la recogida a quien
 * nunca la tocó.
 */
export function preferenciaHeredada(storage: Pick<Storage, 'getItem'>): boolean | null {
  const valor = storage.getItem(AUTO_RECOGER_KEY);
  if (valor === null) return null;
  return valor !== '0';
}

/**
 * [F8.B] Ciclo de vida de la consulta de estado a Rust.
 *
 * Antes esto era un booleano derivado (`confirmando: !!folder && estado === null`) y un
 * `catch` que dejaba `confirmado` a `null`: como `estado` también es `null` sin respuesta,
 * una consulta **fallida** y una **pendiente** quedaban indistinguibles, y el fallo solo se
 * anunciaba en un toast que se desvanece.
 *
 * Es una unión discriminada y no dos o tres booleanos porque esos estados son mutuamente
 * excluyentes: con banderas sueltas se pueden construir combinaciones imposibles
 * (`pendiente && fallida`). Un solo valor no las admite por construcción.
 *
 * No es una segunda autoridad sobre nada: `confirmado` sigue siendo lo único que dice qué
 * hay (activo, referencia vigente, suspensión). Esto solo describe **la consulta**.
 *
 * - `inicial`   — aún no se ha preguntado nada (primer render). No es «pendiente»: no hay
 *                 consulta en vuelo, y anunciar «comprobando» sería inventarse una espera.
 * - `pendiente` — hay una consulta para la carpeta actual **sin respuesta**.
 * - `resuelta`  — Rust respondió para la carpeta actual y su estado mandó.
 * - `fallida`   — la consulta para la carpeta actual falló. Lleva el motivo para no perder
 *                 el diagnóstico, y **no** afirma nada sobre activo ni sobre la referencia.
 */
export type FaseDeConsulta = 'inicial' | 'pendiente' | 'resuelta' | 'fallida';

interface UseRecogidaAutomaticaOptions {
  /** Carpeta de grabaciones (la vigilada, no la del fichero elegido a mano). */
  folder: string | null;
  /**
   * Guarda y analiza una grabación. Se inyecta desde `App` para que siga viviendo en
   * `useBenchmarks` y no haya dos flujos de guardado distintos.
   */
  process: (
    log: FinishedLog,
    setup: RecordedSetup | null
  ) => Promise<ResultadoDeGuardado | null>;
  /**
   * Instantánea de la configuración vigente, leída al detectar la grabación.
   *
   * **No se pasa desde `App` a propósito.** Una recogida automática se detecta cada 5 s y
   * puede ser de hace días (la carpeta se vigila aunque el juego esté cerrado), así que la
   * configuración de este instante no la describe. Sin captura y con la evidencia temporal
   * del propio nombre del fichero, `useBenchmarks` deja la configuración en desconocido en
   * vez de atribuirle la actual (sección 14). Existe para pruebas y para un futuro en el que
   * la captura viaje con su propia hora de grabación.
   */
  captureSetup?: () => RecordedSetup | null;
  /** Aviso al usuario (toast global). */
  onNotify?: (msg: string) => void;
}

/**
 * Dueño **único** de la recogida automática, montado en `App`.
 *
 * Antes el vigilante vivía dentro de `BenchmarksView`: navegar a otra pantalla lo desmontaba
 * y con él se perdían los reintentos y la última grabación, así que la recogida dependía de
 * qué pantalla estuviera abierta. Aquí el montaje es de la ventana entera y la decisión de
 * sondear es de Rust: el frontend no tiene su propia idea de qué carpeta está referenciada.
 *
 * No se introduce ningún hilo de proceso nuevo: sigue siendo sondeo desde el frontend cada
 * `POLL_MS`, con Rust como autoridad de qué es nuevo y de la preferencia.
 */
export function useRecogidaAutomatica({
  folder,
  process,
  captureSetup,
  onNotify,
}: UseRecogidaAutomaticaOptions) {
  // Estado confirmado por Rust. `null` mientras no se sabe, o mientras el que hay es de
  // otra carpeta: **nunca** se sondea con el estado de una carpeta distinta.
  const [confirmado, setConfirmado] = useState<{
    carpeta: string | null;
    estado: EstadoDeRecogida;
  } | null>(null);
  /**
   * Suspensión **declarada por el vigilante** (no por Rust), con su motivo.
   *
   * El registro está roto: ni se sondea ni se insiste sola. Solo lo levanta una consulta
   * posterior que **compruebe** que ya se puede leer. `null` = el vigilante no declara nada.
   *
   * Vive aparte de la suspensión de Rust porque su origen manda: si la puso el vigilante
   * (fallo de escritura), los datos diagnósticos de Rust describen **otra** cosa y no deben
   * acompañarla. Una sola suspensión, una sola fuente.
   */
  const [suspendidaPorFallo, setSuspendidaPorFallo] = useState<string | null>(null);
  /**
   * [F8.B] Ciclo de vida de la consulta **de la carpeta actual**, con su motivo si falló.
   *
   * Se guarda junto a la carpeta a la que pertenece para que una respuesta o un fallo de
   * otra carpeta no pueda pintarse sobre esta: el descarte ya lo hacen `turnoRef` (lecturas)
   * y la comprobación de carpeta de `estado`, y aquí se aplica el mismo criterio.
   */
  const [consulta, setConsulta] = useState<{
    carpeta: string | null;
    fase: FaseDeConsulta;
    motivo: string | null;
  }>({ carpeta: null, fase: 'inicial', motivo: null });
  const [ultima, setUltima] = useState<{ etiqueta: string; desenlace: DesenlaceAutomatico } | null>(
    null
  );
  /**
   * Cola de transiciones que **escriben** el estado en Rust.
   *
   * `turnoRef` descartaba respuestas viejas, pero descartar una respuesta **no** cancela una
   * escritura ya enviada: dos `configurar_recogida` con latencias distintas podían llegar a
   * Rust en orden inverso y dejar persistida la intención equivocada. Serializar aquí
   * garantiza que lo último que se persiste coincide con la última intención del usuario.
   */
  const cadenaRef = useRef<Promise<unknown>>(Promise.resolve());
  // Intención pedida, para poder decir con honestidad cuál manda. No es el estado efectivo:
  // el efectivo es el que devuelve Rust y queda en `confirmado`.
  const intencionRef = useRef(0);
  // Turno de lectura, para descartar respuestas viejas de `estado_recogida`.
  const turnoRef = useRef(0);

  /** Encola una transición: se ejecuta cuando la anterior haya terminado. */
  const enSerie = useCallback(<T,>(tarea: () => Promise<T>): Promise<T> => {
    const siguiente = cadenaRef.current.then(tarea, tarea);
    // La cadena no se rompe si una tarea falla: el siguiente tiene que poder correr.
    cadenaRef.current = siguiente.catch(() => undefined);
    return siguiente;
  }, []);

  // `onNotify` va por ref: llega inline (`setToast`) y cambia de identidad en cada render.
  // Si `consultar` dependiera de él, el efecto de arranque se reiniciaría sin parar y el
  // estado confirmado no llegaría a asentarse, así que nunca se sondearía.
  const onNotifyRef = useRef(onNotify);
  onNotifyRef.current = onNotify;

  /**
   * Pregunta el estado a Rust y, si hace falta, **inicializa** la preferencia.
   *
   * Inicializar y cambiar la preferencia son cosas distintas: aquí se arranca sabiendo lo
   * que había antes (`heredada`), no se ejecuta una orden del usuario. Rust decide si
   * aplicarla (solo cuando no tiene decisión propia).
   */
  const consultar = useCallback(async () => {
    const turno = ++turnoRef.current;
    const deEstaCarpeta = folder;
    // La consulta pasa a «pendiente» **para esta carpeta** antes de encolarse. No se marca
    // como pendiente la de otra carpeta: una respuesta vieja no debe cambiar lo que se ve.
    setConsulta({ carpeta: deEstaCarpeta, fase: 'pendiente', motivo: null });
    // La inicialización **escribe** (fija la preferencia y la referencia), así que va por la
    // misma cola que las órdenes del usuario: si se cruzan, la última intención manda.
    await enSerie(async () => {
      try {
        let siguiente = await api.estadoRecogida(deEstaCarpeta);
        if (turno !== turnoRef.current) return;

        // Instalación nueva o migración: hay que dejar la preferencia decidida **y**, si
        // toca activar, la referencia establecida. No se hace al pulsar el interruptor:
        // entonces nadie habría inicializado nunca una instalación nueva.
        if (!siguiente.suspendida) {
          siguiente = await api.inicializarRecogida(
            deEstaCarpeta,
            preferenciaHeredada(localStorage)
          );
          if (turno !== turnoRef.current) return;
          // La clave heredada solo se retira cuando Rust **confirma** que la decisión quedó
          // persistida. Una respuesta suspendida o un error no lo acreditan.
          if (!siguiente.suspendida && siguiente.decidido) {
            localStorage.removeItem(AUTO_RECOGER_KEY);
          }
        }

        setConfirmado({ carpeta: deEstaCarpeta, estado: siguiente });
        // Consulta resuelta: el estado confirmado manda y se retira cualquier aviso de
        // fallo anterior. Esto es lo que hace que una consulta posterior válida (por
        // ejemplo tras `refrescar`) limpie el aviso, sin temporizadores ni reintentos.
        setConsulta({ carpeta: deEstaCarpeta, fase: 'resuelta', motivo: null });
        // Una sola fuente: la suspensión y sus datos diagnósticos viajan juntos en
        // `siguiente` (el estado confirmado de esta carpeta). Aquí solo se refleja el
        // aviso del vigilante, que es **otra** suspensión y por eso vive aparte.
        setSuspendidaPorFallo(null);
        if (siguiente.suspendida) onNotifyRef.current?.(siguiente.suspendida);
      } catch (e) {
        if (turno !== turnoRef.current) return;
        setConfirmado(null);
        // [F8.B] El fallo queda **representado en el estado**, no solo en un toast que se
        // desvanece: la vista distingue «falló» de «aún no ha respondido». No se guarda
        // ningún dato de Rust, porque no lo hay: un fallo no acredita ni `activo` ni la
        // ausencia de referencia vigente.
        setConsulta({
          carpeta: deEstaCarpeta,
          fase: 'fallida',
          motivo: `No se pudo consultar la recogida automática: ${e}`,
        });
        onNotifyRef.current?.(`No se pudo consultar la recogida automática: ${e}`);
      }
    });
  }, [folder, enSerie]);

  // Al arrancar y cada vez que cambia la carpeta se vuelve a preguntar a Rust. Mientras
  // tanto, la autorización anterior se invalida **de inmediato** (no se sondea con el estado
  // confirmado de otra carpeta).
  useEffect(() => {
    setConfirmado(null);
    void consultar();
  }, [consultar]);

  /**
   * Enciende o apaga la recogida: orden **explícita** del usuario.
   *
   * Se **serializa** con cualquier otra transición de configuración. Antes se descartaban
   * respuestas viejas, pero eso no cancela escrituras ya enviadas: dos peticiones con
   * latencias distintas podían persistir en Rust en orden inverso y dejar guardada la
   * intención que el usuario ya había cambiado.
   *
   * La autorización para empezar candidatos nuevos se retira **al empezar**, no al recibir la
   * respuesta: si se apaga, no se recoge nada más mientras la petición está en vuelo. Una
   * operación ya iniciada conserva su desenlace y su marca.
   */
  const configurar = useCallback(
    async (activo: boolean) => {
      if (!folder) {
        onNotifyRef.current?.(
          'Elige la carpeta de grabaciones antes de activar la recogida automática.'
        );
        return;
      }
      const deEstaCarpeta = folder;
      const intencion = ++intencionRef.current;
      // Invalidación inmediata: el estado confirmado anterior deja de autorizar nada en
      // cuanto se pide un cambio que puede modificar la decisión persistida.
      setConfirmado(null);
      // [F8.B] La escritura es también «esperar respuesta de Rust»: sin esto, durante el
      // cambio de preferencia no habría ni estado confirmado ni consulta pendiente, y la
      // vista no tendría fase que enseñar. Se reutiliza `pendiente`; el desenlace de la
      // escritura escribe su propia fase al llegar.
      setConsulta({ carpeta: deEstaCarpeta, fase: 'pendiente', motivo: null });

      await enSerie(async () => {
        try {
          const siguiente = await api.configurarRecogida(deEstaCarpeta, activo);
          // Una intención posterior ya manda: esta respuesta no se pinta ni se avisa. Ojo:
          // la escritura **sí** se envió; lo que se descarta es la respuesta.
          if (intencion !== intencionRef.current) return;
          setConfirmado({ carpeta: deEstaCarpeta, estado: siguiente });
          // La escritura respondió: hay estado confirmado, así que la consulta queda
          // resuelta (y se retira cualquier aviso de fallo anterior de esta carpeta).
          setConsulta({ carpeta: deEstaCarpeta, fase: 'resuelta', motivo: null });
          // Igual que en `consultar`: el estado confirmado es la única fuente de la
          // suspensión de Rust, y con ella vuelven sus datos diagnósticos.
          setSuspendidaPorFallo(null);
          if (siguiente.suspendida) {
            onNotifyRef.current?.(siguiente.suspendida);
          } else if (!activo) {
            onNotifyRef.current?.('Guardado automático desactivado.');
          } else if (!siguiente.referencia_vigente) {
            // Se pidió activar pero no hay carpeta con referencia: la intención quedó
            // guardada, y se dice tal cual en vez de anunciar una activación que no sondea.
            onNotifyRef.current?.(
              '✓ Guardado automático activado. Elige la carpeta de grabaciones para empezar.'
            );
          } else {
            onNotifyRef.current?.(
              '✓ Guardado automático activado. Graba con Shift + F2 dentro del juego.'
            );
          }
        } catch (e) {
          if (intencion !== intencionRef.current) return;
          // [F8.B] La escritura falló: se presenta como consulta fallida (no hay estado que
          // enseñar, y afirmar lo contrario sería inventarlo). La relectura de abajo la
          // sustituirá por una fase resuelta en cuanto Rust conteste.
          setConsulta({
            carpeta: deEstaCarpeta,
            fase: 'fallida',
            motivo: `No se pudo cambiar la recogida automática: ${e}`,
          });
          onNotifyRef.current?.(`No se pudo cambiar la recogida automática: ${e}`);
          // Se relee: si Rust rechazó activar (enumeración incompleta), el estado real no es
          // el que se pidió.
          void consultar();
        }
      });
    },
    [folder, consultar, enSerie]
  );

  // El estado solo vale para **su** carpeta. Con esto, una respuesta lenta de la carpeta
  // anterior no puede autorizar un sondeo sobre la nueva.
  const estado = confirmado?.carpeta === folder ? confirmado.estado : null;
  /**
   * La suspensión **vigente**, con su origen y sus datos diagnósticos juntos.
   *
   * Hay dos orígenes y **solo uno manda a la vez** (el del vigilante prevalece, igual que
   * antes), pero cada uno arrastra sus propios datos: el de Rust lleva `detalle` y `corrupto`
   * de **esa** respuesta; el del vigilante no lleva diagnóstico de Rust, porque describiría
   * otro problema.
   *
   * Antes eran tres estados paralelos (`suspendidaPorFallo`, `detalleSuspension`,
   * `corruptoSuspension`) y la condición de salida se comparaba contra el primero: cuando
   * Rust declaraba la suspensión, `suspendidaPorFallo` **no** era `null` y se ocultaban
   * justo los campos de esa misma suspensión. Agruparlos impide que mensaje y diagnóstico
   * puedan venir de fuentes distintas.
   */
  const suspensionDeRust = estado?.suspendida
    ? {
        motivo: estado.suspendida,
        detalle: estado.detalle ?? null,
        corrupto: estado.corrupto ?? null,
      }
    : null;
  const suspensionVigente: {
    motivo: string;
    detalle: string | null;
    corrupto: boolean | null;
  } | null = suspendidaPorFallo
    ? { motivo: suspendidaPorFallo, detalle: null, corrupto: null }
    : suspensionDeRust;
  const suspendida = suspensionVigente?.motivo ?? null;
  // Una suspensión causada por una marca que no se pudo escribir se distingue de la que
  // declara Rust: la primera solo necesita reintentar la marca, no dejar de sondear.
  const [suspendidaPorMarca, setSuspendidaPorMarca] = useState(false);

  // Solo se sondea con preferencia activa, carpeta elegida y referencia vigente. Las tres
  // condiciones las fija Rust: si falta alguna, no hay nada que recoger todavía.
  const sondear =
    !!folder && estado !== null && estado.activo && estado.referencia_vigente && !suspendida;

  const { checkNow, checking } = useLogWatcher({
    folder,
    enabled: sondear,
    // «Roto» de verdad es lo que declara **Rust** (registro corrupto o ilegible): con eso no
    // se insiste. Una suspensión por marca pendiente es distinta: el registro existe y lo que
    // hay que hacer es reintentar la marca, así que el sondeo debe seguir corriendo para
    // poder recuperarla.
    estadoGlobalRoto: suspendida !== null && !suspendidaPorMarca,
    captureSetup,
    process,
    onFound: (log, desenlace) => {
      // Solo se describe como «última guardada» lo que se guardó de verdad: un duplicado o
      // una candidata fuera de retención no son grabaciones nuevas.
      if (desenlace === 'guardada') {
        setUltima({ etiqueta: `${log.program} · ${log.timestamp}`, desenlace });
      }
    },
    onSuspender: (motivo) => {
      // Dos motivos que **no** se recuperan igual (C3):
      //
      // - `lectura`: el registro no se puede leer o Rust lo declara corrupto. Escribir no lo
      //   arregla, así que no se reanuda por que una marca llegue a persistirse.
      // - `escritura`: se lee, pero no acepta escrituras; hay marcas pendientes.
      setSuspendidaPorMarca(motivo === 'escritura');
      setSuspendidaPorFallo(
        motivo === 'lectura'
          ? 'Registro de grabaciones no disponible. La recogida automática está detenida.'
          : 'No se pudo registrar una grabación. La recogida automática está en pausa hasta que se pueda escribir el registro.'
      );
    },
    onReanudar: (motivo) => {
      // Solo se reanuda un problema de **escritura**, y solo porque la marca se ha persistido
      // de verdad. Una suspensión por lectura o un registro corrupto lo decide Rust: no se
      // levanta aquí aunque una escritura funcione, porque eso no acredita que el registro se
      // vuelva a leer bien.
      if (motivo !== 'escritura') return;
      setSuspendidaPorMarca(false);
      if (!estado?.suspendida) setSuspendidaPorFallo(null);
    },
    onMarcasRecuperadas: (rutas) => {
      onNotifyRef.current?.(
        rutas.length === 1
          ? 'Se recuperó el registro de una grabación guardada. Nada se ha vuelto a analizar.'
          : `Se recuperó el registro de ${rutas.length} grabaciones guardadas. Nada se ha vuelto a analizar.`
      );
    },
    onError: (msg) => onNotifyRef.current?.(msg),
  });

  return {
    /** `null` = todavía no se sabe. */
    estado,
    activo: estado?.activo ?? false,
    suspendida,
    /**
     * [T5] Causa técnica de la suspensión **vigente**, para un desplegable de diagnóstico.
     *
     * No sustituye a `suspendida`: son dos textos distintos y con propósitos distintos. Es
     * `null` cuando la suspensión vigente la puso el vigilante, porque entonces el detalle de
     * Rust describiría otro problema.
     */
    detalleSuspension: suspensionVigente?.detalle ?? null,
    /** [T5] `true` = contenido inválido; `false` = no se pudo leer. Lo decide Rust. */
    corruptoSuspension: suspensionVigente?.corrupto ?? null,
    /**
     * Carpeta cuya vigilancia **Rust confirmó**, o `null` si aún no hay confirmación.
     *
     * Es información de presentación derivada de lo que ya se sabe, no un estado nuevo:
     * es la carpeta de la respuesta confirmada, y solo se informa cuando esa respuesta es
     * de la carpeta actual **y su referencia sigue vigente**. Sin referencia vigente, Rust
     * no considera que haya nada que vigilar: anunciar la carpeta como confirmada sería
     * prometer una vigilancia que no existe.
     */
    carpetaConfirmada:
      estado === null || !estado.referencia_vigente ? null : (confirmado?.carpeta ?? null),
    /**
     * [F8.B] La consulta de **esta** carpeta está en vuelo y aún no hay respuesta.
     *
     * Antes se derivaba de `estado === null`, y por eso un fallo se veía como «pendiente».
     * Ahora se lee la fase de la consulta: solo es «pendiente» lo que de verdad espera.
     * Una consulta fallida **no** es pendiente (es `falloDeConsulta`), y una resuelta sin
     * referencia vigente tampoco.
     *
     * Exige además que el fallo no sea el que manda: si la consulta es de otra carpeta, no
     * cuenta. No autoriza nada.
     */
    confirmando: consulta.fase === 'pendiente' && consulta.carpeta === folder,
    /**
     * [F8.B] Motivo del fallo de la consulta **vigente**, o `null` si la última consulta de
     * esta carpeta no falló.
     *
     * Permite un aviso persistente en vez de depender del toast transitorio. No es dato de
     * Rust: no afirma nada sobre `activo`, sobre la referencia vigente ni sobre la
     * suspensión. Una consulta posterior que responda lo retira.
     */
    falloDeConsulta: consulta.fase === 'fallida' && consulta.carpeta === folder
      ? consulta.motivo
      : null,
    ultima: ultima?.etiqueta ?? null,
    checking,
    configurar,
    checkNow,
    /** Vuelve a preguntar a Rust y reintenta las marcas pendientes. */
    refrescar: async () => {
      await registroDeMarcas.reintentarPendientes();
      await consultar();
    },
  };
}
