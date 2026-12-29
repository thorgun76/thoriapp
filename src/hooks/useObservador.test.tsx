import { StrictMode, type ReactNode } from 'react';
import { act, cleanup, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { EstadoObservador } from '../lib/types';
import { useObservador } from './useObservador';

const ipc = vi.hoisted(() => ({ estadoObservador: vi.fn(), configurarObservador: vi.fn() }));
vi.mock('../lib/api', () => ({ api: ipc }));
const estado = (activo: boolean): EstadoObservador => ({
  activo, estado: activo ? 'buscando' : 'apagado', juegos: [], puede_afirmar_que_no_corre: false,
  pasadas: 0, coste_ms: null, error: null, error_preferencia: null,
});
function diferida<T>() {
  let resolver!: (valor: T) => void;
  let rechazar!: (error: unknown) => void;
  const promesa = new Promise<T>((res, rej) => { resolver = res; rechazar = rej; });
  return { promesa, resolver, rechazar };
}
async function liquidar(f: () => void = () => {}) {
  await act(async () => {
    f();
    for (let i = 0; i < 10; i += 1) await Promise.resolve();
  });
}
async function avanzar(ms = 5000) { await liquidar(() => vi.advanceTimersByTime(ms)); }
beforeEach(() => {
  vi.useFakeTimers();
  ipc.estadoObservador.mockReset().mockResolvedValue(estado(true));
  ipc.configurarObservador.mockReset().mockResolvedValue(false);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe('8.D · coordinador único del observador', () => {
  it('StrictMode no duplica el arranque ni solapa lecturas lentas', async () => {
    const lectura = diferida<EstadoObservador>();
    ipc.estadoObservador.mockReturnValueOnce(lectura.promesa);
    const { result, unmount } = renderHook(useObservador, { wrapper: ({ children }: { children: ReactNode }) => <StrictMode>{children}</StrictMode> });
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(1);
    expect(result.current.estado).toBeNull();
    await avanzar(15000);
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(1);
    await liquidar(() => lectura.resolver(estado(true)));
    expect(result.current.estado?.activo).toBe(true);
    await avanzar();
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(2);
    unmount();
    await avanzar(15000);
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(2);
  });
  it('serializa lectura, una escritura y reconciliación; rechaza un segundo clic sin esperar al render', async () => {
    const { result } = renderHook(useObservador);
    await liquidar();
    expect(result.current.estado?.activo).toBe(true);
    const lectura = diferida<EstadoObservador>();
    const escritura = diferida<boolean>();
    const confirmacion = diferida<EstadoObservador>();
    ipc.estadoObservador.mockReturnValueOnce(lectura.promesa).mockReturnValueOnce(confirmacion.promesa);
    ipc.configurarObservador.mockReturnValueOnce(escritura.promesa);
    await avanzar();
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(2);
    await liquidar(() => {
      void result.current.cambiar(false);
      void result.current.cambiar(true);
      result.current.consultar();
    });
    expect(result.current.cambiando).toBe(true);
    expect(ipc.configurarObservador).not.toHaveBeenCalled();
    await avanzar(10000);
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(2);
    await liquidar(() => lectura.resolver(estado(true)));
    expect(ipc.configurarObservador).toHaveBeenCalledTimes(1);
    expect(ipc.configurarObservador).toHaveBeenCalledWith(false);
    await avanzar();
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(2);
    await liquidar(() => escritura.resolver(false));
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(3);
    expect(result.current.estado?.activo).toBe(true);
    expect(result.current.cambiando).toBe(true);
    await avanzar();
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(3);
    await liquidar(() => confirmacion.resolver(estado(false)));
    expect(result.current.estado?.activo).toBe(false);
    expect(result.current.cambiando).toBe(false);
    expect(result.current.errorCambio).toBeNull();
  });
  it('un fallo de guardado deja el estado confirmado y el aviso sobrevive a sondeos correctos', async () => {
    const { result } = renderHook(useObservador);
    await liquidar();
    const fallo = { tipo: 'guardado' as const, detalle: 'E/S' };
    ipc.configurarObservador.mockRejectedValueOnce(fallo);
    ipc.estadoObservador.mockResolvedValue({ ...estado(false), error_preferencia: fallo });
    await liquidar(() => { void result.current.cambiar(false); });
    expect(result.current.estado?.activo).toBe(false);
    expect(result.current.errorPreferencia).toEqual(fallo);
    expect(result.current.errorCambio).toBeNull();
    await avanzar();
    expect(result.current.errorPreferencia).toEqual(fallo);
    ipc.estadoObservador.mockResolvedValue(estado(false));
    await liquidar(() => { void result.current.cambiar(false); });
    expect(ipc.configurarObservador).toHaveBeenLastCalledWith(false);
    expect(result.current.errorPreferencia).toBeNull();
  });
  it('si el IPC de cambio falla, consulta igualmente y no presume que no hubo efecto', async () => {
    const { result } = renderHook(useObservador);
    await liquidar();
    ipc.configurarObservador.mockRejectedValueOnce(new Error('transporte'));
    ipc.estadoObservador.mockResolvedValue(estado(false));
    await liquidar(() => { void result.current.cambiar(false); });
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(2);
    expect(result.current.estado?.activo).toBe(false);
    expect(result.current.errorCambio).toBe('transporte');
    await avanzar();
    expect(result.current.errorCambio).toBe('transporte');
  });
  it('si también falla la reconciliación, no muestra un estado obsoleto y recupera con el siguiente sondeo', async () => {
    const { result } = renderHook(useObservador);
    await liquidar();
    const fallo = { tipo: 'guardado' as const, detalle: 'no escrito' };
    ipc.configurarObservador.mockRejectedValueOnce(fallo);
    ipc.estadoObservador.mockRejectedValueOnce(new Error('sin respuesta'));
    await liquidar(() => { void result.current.cambiar(false); });
    expect(result.current.estado).toBeNull();
    expect(result.current.errorLectura).toBe('sin respuesta');
    expect(result.current.errorPreferencia).toEqual(fallo);
    await liquidar(() => { void result.current.cambiar(true); });
    expect(ipc.configurarObservador).toHaveBeenCalledTimes(1);
    ipc.estadoObservador.mockResolvedValue({ ...estado(false), error_preferencia: fallo });
    await avanzar();
    expect(result.current.estado?.activo).toBe(false);
    expect(result.current.errorLectura).toBeNull();
    expect(result.current.errorPreferencia).toEqual(fallo);
  });
  it('un fallo inicial no escribe preferencias ni hace pasar el estado por apagado', async () => {
    ipc.estadoObservador.mockRejectedValueOnce(new Error('IPC'));
    const { result } = renderHook(useObservador);
    await liquidar();
    expect(result.current.estado).toBeNull();
    expect(result.current.errorLectura).toBe('IPC');
    await liquidar(() => { void result.current.cambiar(false); });
    expect(ipc.configurarObservador).not.toHaveBeenCalled();
    await liquidar(() => result.current.consultar());
    expect(result.current.estado?.activo).toBe(true);
    expect(result.current.errorLectura).toBeNull();
  });
  it('desmontar durante una escritura no inicia más IPC al resolver', async () => {
    const { result, unmount } = renderHook(useObservador);
    await liquidar();
    const escritura = diferida<boolean>();
    ipc.configurarObservador.mockReturnValueOnce(escritura.promesa);
    await liquidar(() => { void result.current.cambiar(false); });
    expect(ipc.configurarObservador).toHaveBeenCalledTimes(1);
    unmount();
    await liquidar(() => escritura.resolver(false));
    await avanzar();
    expect(ipc.estadoObservador).toHaveBeenCalledTimes(1);
  });
});
