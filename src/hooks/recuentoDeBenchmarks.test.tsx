import { StrictMode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, renderHook, waitFor } from '@testing-library/react';
import { api } from '../lib/api';
import type { Benchmark } from '../lib/types';
import { invalidarRecuentoDeBenchmarks, leerHistorialGlobal, useRecuentoDeBenchmarks } from './recuentoDeBenchmarks';

const lista = (n: number) => Array.from({ length: n }, () => ({} as Benchmark));
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

describe('VIS-02: recuento global', () => {
  it('comparte una lectura en vuelo y publica el total confirmado', async () => {
    const spy = vi.spyOn(api, 'loadBenchmarks').mockResolvedValue(lista(51));
    const { result } = renderHook(useRecuentoDeBenchmarks, { wrapper: StrictMode });
    expect(result.current).toBeUndefined();
    await act(async () => { await leerHistorialGlobal(); });
    expect(spy).toHaveBeenCalledTimes(1);
    expect(result.current).toBe(51);
  });
  it('ignora una respuesta anterior a una escritura y usa el nuevo total de Rust', async () => {
    let resolver!: (b: Benchmark[]) => void;
    const pendiente = new Promise<Benchmark[]>(r => { resolver = r; });
    const spy = vi.spyOn(api, 'loadBenchmarks').mockReturnValueOnce(pendiente).mockResolvedValueOnce(lista(52));
    const { result } = renderHook(useRecuentoDeBenchmarks);
    await waitFor(() => expect(spy).toHaveBeenCalledTimes(1));
    act(invalidarRecuentoDeBenchmarks);
    await waitFor(() => expect(result.current).toBe(52));
    await act(async () => { resolver(lista(51)); await pendiente; });
    expect(result.current).toBe(52);
  });
  it('no convierte un fallo de lectura en un historial vacío; acepta cero real al recuperar', async () => {
    const spy = vi.spyOn(api, 'loadBenchmarks').mockResolvedValueOnce(lista(51)).mockRejectedValueOnce(new Error('IPC')).mockResolvedValueOnce([]);
    const { result } = renderHook(useRecuentoDeBenchmarks);
    await waitFor(() => expect(result.current).toBe(51));
    await act(async () => { invalidarRecuentoDeBenchmarks(); });
    expect(spy).toHaveBeenCalledTimes(2);
    expect(result.current).toBeUndefined();
    act(invalidarRecuentoDeBenchmarks);
    await waitFor(() => expect(result.current).toBe(0));
  });
});
