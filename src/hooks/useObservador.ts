import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../lib/api';
import type { ErrorPreferenciaObservador, EstadoObservador } from '../lib/types';

const INTERVALO_MS = 5000;

function detalleDe(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function esErrorDeGuardado(error: unknown): error is ErrorPreferenciaObservador {
  return typeof error === 'object' && error !== null && 'tipo' in error &&
    error.tipo === 'guardado' && 'detalle' in error && typeof error.detalle === 'string';
}

/** Una sola instancia en App. No depende del montaje de Configuración ni del idioma. */
export function useObservador() {
  const [estado, setEstado] = useState<EstadoObservador | null>(null);
  const [errorPreferencia, setErrorPreferencia] = useState<ErrorPreferenciaObservador | null>(null);
  const [errorLectura, setErrorLectura] = useState<string | null>(null);
  const [errorCambio, setErrorCambio] = useState<string | null>(null);
  const [cambiando, setCambiando] = useState(false);
  const confirmado = useRef<EstadoObservador | null>(null);
  const montado = useRef(false);
  const lecturaEnVuelo = useRef<Promise<void> | null>(null);
  const cambioEnVuelo = useRef(false);

  const leer = useCallback((): Promise<void> => {
    // También reutiliza una lectura pendiente durante el replay de efectos de StrictMode.
    if (lecturaEnVuelo.current) return lecturaEnVuelo.current;
    const lectura = (async () => {
      try {
        const respuesta = await api.estadoObservador();
        if (!respuesta || typeof respuesta.activo !== 'boolean' || respuesta.error_preferencia === undefined) {
          throw new Error('estado_observador: respuesta sin estado');
        }
        if (!montado.current) return;
        confirmado.current = respuesta;
        setEstado(respuesta);
        setErrorPreferencia(respuesta.error_preferencia);
        setErrorLectura(null);
      } catch (error) {
        if (!montado.current) return;
        // No mostrar como vigente una confirmación antigua, pero conservar el aviso
        // independiente de persistencia hasta recibir una nueva respuesta de Rust.
        confirmado.current = null;
        setEstado(null);
        setErrorLectura(detalleDe(error));
      }
    })();
    lecturaEnVuelo.current = lectura;
    void lectura.then(() => {
      if (lecturaEnVuelo.current === lectura) lecturaEnVuelo.current = null;
    });
    return lectura;
  }, []);

  const consultar = useCallback(() => {
    if (!montado.current || cambioEnVuelo.current) return;
    void leer();
  }, [leer]);

  useEffect(() => {
    montado.current = true;
    consultar();
    const temporizador = setInterval(consultar, INTERVALO_MS);
    return () => {
      montado.current = false;
      clearInterval(temporizador);
    };
  }, [consultar]);

  const cambiar = useCallback(async (activo: boolean) => {
    if (!montado.current || cambioEnVuelo.current || !confirmado.current) return;
    // La exclusión se adquiere ANTES del primer await y antes de renderizar disabled.
    // Si hay una consulta en vuelo, esta termina antes de emitir la escritura.
    cambioEnVuelo.current = true;
    setCambiando(true);
    setErrorCambio(null);
    try {
      await lecturaEnVuelo.current;
      if (!montado.current) return;
      try {
        await api.configurarObservador(activo);
      } catch (error) {
        if (!montado.current) return;
        if (esErrorDeGuardado(error)) setErrorPreferencia(error);
        else setErrorCambio(detalleDe(error));
      }
      // También después de una excepción: Rust podría haber aplicado el cambio.
      // Nunca se publica el valor solicitado como si fuese el estado confirmado.
      if (montado.current) await leer();
    } finally {
      cambioEnVuelo.current = false;
      if (montado.current) setCambiando(false);
    }
  }, [leer]);

  return { estado, errorPreferencia, errorLectura, errorCambio, cambiando, cambiar, consultar };
}

export type ControlObservador = ReturnType<typeof useObservador>;
