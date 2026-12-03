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
  // El registro está roto: ni se sondea ni se insiste sola. Solo lo levanta una consulta
  // posterior que **compruebe** que ya se puede leer.
  const [suspendidaPorFallo, setSuspendidaPorFallo] = useState<string | null>(null);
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
        setSuspendidaPorFallo(siguiente.suspendida ?? null);
        if (siguiente.suspendida) onNotifyRef.current?.(siguiente.suspendida);
      } catch (e) {
        if (turno !== turnoRef.current) return;
        setConfirmado(null);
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

      await enSerie(async () => {
        try {
          const siguiente = await api.configurarRecogida(deEstaCarpeta, activo);
          // Una intención posterior ya manda: esta respuesta no se pinta ni se avisa. Ojo:
          // la escritura **sí** se envió; lo que se descarta es la respuesta.
          if (intencion !== intencionRef.current) return;
          setConfirmado({ carpeta: deEstaCarpeta, estado: siguiente });
          setSuspendidaPorFallo(siguiente.suspendida ?? null);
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
  const suspendida = suspendidaPorFallo ?? estado?.suspendida ?? null;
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
     * La carpeta está elegida y la referencia vigente, pero Rust todavía no confirmó.
     *
     * Se deriva de `folder` y de la ausencia de confirmación; no autoriza nada.
     */
    confirmando: !!folder && estado === null,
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
