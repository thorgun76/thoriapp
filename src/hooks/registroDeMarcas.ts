import { api } from '../lib/api';

/**
 * Respuesta de Rust cuando el registro de grabaciones no se puede escribir.
 *
 * Se reconoce por el contrato mínimo que fija el backend, no por el texto libre del mensaje:
 * un cambio de redacción no puede cambiar el comportamiento.
 */
export const PREFIJO_FALLO_REGISTRO = 'registro:';

/** Clase de fallo, según quién lo provocó. */
export type ClaseDeFallo = 'registro' | 'carpeta';

/**
 * Clasifica un fallo por el **contrato** que devuelve Rust (prefijo), no buscando palabras.
 */
export function clasificarFallo(error: unknown): ClaseDeFallo {
  const texto = typeof error === 'string' ? error : error instanceof Error ? error.message : '';
  return texto.startsWith(PREFIJO_FALLO_REGISTRO) ? 'registro' : 'carpeta';
}

/**
 * Motivo por el que se ha suspendido la recogida automática.
 *
 * Se distinguen dos cosas que **no** se recuperan igual (C3):
 *
 * - `lectura`: no se puede **leer** el registro, o Rust lo declara corrupto. Escribir no lo
 *   arregla, así que no se reanuda por el hecho de que una marca llegue a persistirse.
 * - `escritura`: el registro se lee, pero no acepta **escrituras**; hay marcas pendientes.
 *   Se reanuda en cuanto una marca se persiste de verdad —nunca por una lectura correcta—.
 */
export type MotivoDeSuspension = 'lectura' | 'escritura';

/**
 * Único responsable de **marcar** grabaciones como procesadas.
 *
 * Existe porque antes había dos: `useBenchmarks` marcaba al guardar a mano y `useLogWatcher`
 * volvía a marcar la misma ruta al recogerla sola. Eso son dos intentos por desenlace y, peor,
 * un fallo de marcado manual no entraba en la lista de pendientes de la automática, así que se
 * perdía. Aquí hay **un solo** intento inicial por desenlace, dé igual quién lo provocó.
 *
 * No es una cola persistente: lo pendiente vive en memoria y no sobrevive a cerrar la app. Al
 * arrancar de nuevo, la referencia de `watch_state.json` y el historial de benchmarks siguen
 * siendo la verdad; una marca perdida solo hace que la grabación se vuelva a ver como nueva, y
 * Rust la reconoce como `duplicada` sin escribir nada.
 *
 * **No hay atomicidad conjunta** con el guardado del benchmark: son dos escrituras distintas
 * (`benchmarks.json` y `watch_state.json`), cada una atómica por separado. Un guardado
 * confirmado puede quedarse sin marca; nunca al contrario.
 */
export class RegistroDeMarcas {
  /** Rutas cuyo guardado ya es terminal pero cuya marca no llegó a persistirse. */
  private pendientes = new Set<string>();
  /** Rutas cuya marca **sí** quedó escrita: evita el segundo intento en la misma pasada. */
  private marcadas = new Set<string>();
  /** Rutas que ya fallaron al marcar y de las que ya se avisó, para no repetir el aviso. */
  private avisadas = new Set<string>();
  private ocupado = false;
  private suspendida: MotivoDeSuspension | null = null;
  private oyentes = new Set<() => void>();

  /** Suscripción al cambio de estado (para que la interfaz reaccione). */
  suscribir(oyente: () => void): () => void {
    this.oyentes.add(oyente);
    return () => {
      this.oyentes.delete(oyente);
    };
  }

  private avisar(): void {
    for (const oyente of this.oyentes) oyente();
  }

  /** ¿Está suspendida la recogida automática por un fallo del registro? */
  get suspension(): MotivoDeSuspension | null {
    return this.suspendida;
  }

  /** Rutas pendientes de marca, en orden de llegada. */
  get rutasPendientes(): string[] {
    return Array.from(this.pendientes);
  }

  get hayPendientes(): boolean {
    return this.pendientes.size > 0;
  }

  /** ¿Se puede iniciar una recogida **nueva**? Sin registro sano, no. */
  get permiteRecogerNuevo(): boolean {
    return this.suspendida === null && this.pendientes.size === 0;
  }

  /**
   * Marca una ruta que ya tiene desenlace terminal. **Único punto de marcado** de la app.
   *
   * Devuelve `true` si la marca quedó persistida. Si falla, la ruta queda pendiente y la
   * recogida automática se suspende; el desenlace del guardado **no** se toca.
   *
   * Un intento ya en curso no se solapa con otro: serializar aquí evita dos escrituras del
   * mismo fichero peleándose.
   */
  async marcar(ruta: string): Promise<boolean> {
    // Idempotente: un segundo intento para la misma ruta no vuelve a escribir. Así hay
    // **un solo** intento inicial por desenlace, dé igual quién lo pida (B2/B3).
    if (this.marcadas.has(ruta)) return true;
    if (this.ocupado) {
      // Otra marca en vuelo: se apunta como pendiente y la recuperación la reintentará.
      this.pendientes.add(ruta);
      this.avisar();
      return false;
    }
    this.ocupado = true;
    try {
      await api.markLogsProcessed([ruta]);
      this.pendientes.delete(ruta);
      this.avisadas.delete(ruta);
      this.marcadas.add(ruta);
      // Una escritura correcta **sí** acredita que el registro vuelve a aceptar marcas; es
      // distinto de una mera lectura (ver `leerRegistro`).
      if (this.pendientes.size === 0) this.suspendida = null;
      this.avisar();
      return true;
    } catch (e) {
      this.pendientes.add(ruta);
      if (clasificarFallo(e) === 'registro') this.suspendida = 'escritura';
      this.avisar();
      return false;
    } finally {
      this.ocupado = false;
    }
  }

  /**
   * Reintenta las marcas pendientes, **sin analizar ni guardar nada**.
   *
   * No depende de que haya autorización para recoger grabaciones nuevas: se puede llamar con
   * la recogida apagada o sin carpeta. Devuelve las rutas que quedaron marcadas.
   *
   * Si un reintento falla, se para: no tiene sentido seguir con las demás cuando el registro
   * ha dejado de aceptar escrituras.
   */
  async reintentarPendientes(): Promise<string[]> {
    if (this.ocupado) return [];
    const hechas: string[] = [];
    this.ocupado = true;
    try {
      for (const ruta of Array.from(this.pendientes)) {
        try {
          await api.markLogsProcessed([ruta]);
          this.pendientes.delete(ruta);
          this.avisadas.delete(ruta);
          this.marcadas.add(ruta);
          hechas.push(ruta);
        } catch {
          // Sigue pendiente. No se insiste con las demás: el registro no acepta escrituras.
          this.suspendida = this.suspendida ?? 'escritura';
          break;
        }
      }
      if (this.pendientes.size === 0 && hechas.length > 0) {
        // Recuperación **acreditada por una escritura**, no por una lectura correcta.
        this.suspendida = null;
      }
    } finally {
      this.ocupado = false;
      this.avisar();
    }
    return hechas;
  }

  /**
   * Comprueba si el registro se puede **leer**.
   *
   * Deliberadamente **no** levanta la suspensión: una lectura correcta no acredita que una
   * escritura fallida se haya recuperado. Solo `marcar` o `reintentarPendientes` pueden
   * reanudar, porque son los que demuestran que se puede escribir.
   */
  async puedeLeerse(): Promise<boolean> {
    try {
      await api.estadoRecogida(null);
      return true;
    } catch {
      return false;
    }
  }

  /** Vuelve a dejar la ruta como pendiente (p. ej. si se pierde una marca en disco). */
  recordarPendiente(ruta: string): void {
    this.pendientes.add(ruta);
    this.avisar();
  }

  /** ¿La marca de esta ruta ya quedó escrita? Evita el segundo intento por desenlace. */
  yaMarcada(ruta: string): boolean {
    return this.marcadas.has(ruta);
  }

  /** ¿Ya se avisó de esta ruta? Sirve para no repetir el aviso de marca fallida. */
  yaAvisada(ruta: string): boolean {
    return this.avisadas.has(ruta);
  }

  marcarAvisada(ruta: string): void {
    this.avisadas.add(ruta);
  }

  /** Solo para pruebas y para reiniciar la vista tras una recuperación externa. */
  reiniciar(): void {
    this.pendientes.clear();
    this.avisadas.clear();
    this.marcadas.clear();
    this.ocupado = false;
    this.suspendida = null;
    this.avisar();
  }
}

/**
 * Instancia compartida de la app.
 *
 * Es un módulo y no un contexto de React a propósito: la recogida automática vive en `App` y
 * la vista de benchmarks puede estar desmontada, así que un contexto se quedaría sin dueño
 * justo cuando hace falta. El estado que sobrevive a navegar es precisamente lo que B2/B3
 * exige que sobreviva.
 */
export const registroDeMarcas = new RegistroDeMarcas();
