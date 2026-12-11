import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, renderHook, waitFor } from '@testing-library/react';
import { api } from '../lib/api';
import { useLibrary } from './useLibrary';

afterEach(cleanup);

beforeEach(() => {
  vi.restoreAllMocks();
  vi.spyOn(api, 'scanLibrary').mockResolvedValue([
    { appid: 2646460, name: 'Soulmask', installed: true, launcher: 'steam' },
  ]);
  vi.spyOn(api, 'refreshLibrary').mockResolvedValue([
    // El mismo juego desde otro launcher: debe quedar oculto.
    { name: 'Soulmask', launcher: 'lutris', install_path: '', appid: 2646460, cover_key: 'soulmask' },
    { name: 'Star Valor', launcher: 'lutris', install_path: '', appid: null, cover_key: 'star-valor' },
  ]);
});

describe('useLibrary', () => {
  it('oculta los duplicados de Steam y los cuenta', async () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));

    await act(async () => {
      await result.current.loadInitial();
    });

    await waitFor(() => expect(result.current.externalGames).toHaveLength(1));
    expect(result.current.externalGames[0].name).toBe('Star Valor');
    expect(result.current.hiddenDuplicates).toBe(1);
  });

  it('mantiene estable la identidad de loadInitial', async () => {
    // Regresión: cuando `scanExternal` dependía de `library`, `loadInitial`
    // cambiaba en cada escaneo y el efecto de arranque de App.tsx se volvía a
    // ejecutar: la app escaneaba en bucle y parpadeaba.
    const { result, rerender } = renderHook(() => useLibrary({ getHwTags: () => [] }));

    const firstLoad = result.current.loadInitial;
    const firstScan = result.current.rescanExternal;

    await act(async () => {
      await result.current.loadInitial();
    });

    expect(result.current.loadInitial).toBe(firstLoad);
    expect(result.current.rescanExternal).toBe(firstScan);

    rerender();
    expect(result.current.loadInitial).toBe(firstLoad);
  });

  it('un solo escaneo al cargar', async () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));

    await act(async () => {
      await result.current.loadInitial();
    });

    expect(api.refreshLibrary).toHaveBeenCalledTimes(1);
  });

  it('el re-escaneo manual usa la biblioteca de Steam ya cargada', async () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));

    await act(async () => {
      await result.current.loadInitial();
    });
    await act(async () => {
      await result.current.rescanExternal();
    });

    // Sin el ref, el segundo escaneo compararía contra el estado del primer
    // render (vacío) y volvería a mostrar Soulmask duplicado.
    expect(result.current.externalGames.map((g) => g.name)).toEqual(['Star Valor']);
  });

  it('el aviso del re-escaneo no menciona desinstalados de Heronite', async () => {
    const onNotify = vi.fn();

    const { result } = renderHook(() => useLibrary({ getHwTags: () => [], onNotify }));
    await act(async () => {
      await result.current.loadInitial();
    });
    onNotify.mockClear();
    await act(async () => {
      await result.current.rescanExternal();
    });

    // Mensaje base completo, sin sufijo de desinstalados.
    expect(onNotify).toHaveBeenCalledWith('✓ Re-escaneo completado: 1 juegos (1 de lutris)');
    expect(onNotify).not.toHaveBeenCalledWith(expect.stringContaining('desinstalado'));
  });

  it('avisa cuando el re-escaneo no encuentra juegos', async () => {
    vi.spyOn(api, 'refreshLibrary').mockResolvedValue([]);
    const onNotify = vi.fn();

    const { result } = renderHook(() => useLibrary({ getHwTags: () => [], onNotify }));
    await act(async () => {
      await result.current.loadInitial();
    });
    onNotify.mockClear();
    await act(async () => {
      await result.current.rescanExternal();
    });

    expect(onNotify).toHaveBeenCalledWith('ℹ️ No se encontraron juegos en launchers externos');
  });

  it('avisa del error del re-escaneo y restaura scanningLaunchers', async () => {
    const onNotify = vi.fn();
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [], onNotify }));
    await act(async () => {
      await result.current.loadInitial();
    });

    vi.spyOn(api, 'refreshLibrary').mockRejectedValue(new Error('boom'));
    await act(async () => {
      await result.current.rescanExternal();
    });

    expect(onNotify).toHaveBeenCalledWith('❌ Error al escanear launchers');
    expect(result.current.scanningLaunchers).toBe(false);
  });
});
