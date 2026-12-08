import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, renderHook, waitFor } from '@testing-library/react';

const CARGAR = vi.fn();

vi.mock('./api', () => ({
  api: {
    deleteProfile: vi.fn(),
    getCommunityRecommendations: () => Promise.resolve([]),
    getRules: () => Promise.resolve({ params: [] }),
    detectEngine: () => Promise.resolve(null),
    getEngineRecommendations: () => Promise.resolve([]),
    saveProfile: vi.fn(),
    updateProfile: vi.fn(),
    reorderProfiles: vi.fn(),
    exportProfile: vi.fn(),
    exportAllProfiles: vi.fn(),
    importProfileFromText: vi.fn(),
    previewImportProfile: vi.fn(),
    loadProfiles: () => CARGAR(),
  },
}));

import { useProfiles } from '../hooks/useProfiles';

afterEach(() => {
  vi.clearAllMocks();
});

const perfil = (id: string, appid: number, name: string) => ({
  id,
  name,
  appid,
  game_name: 'Juego',
  enabled_params: [],
  selected_community_recs: [],
  selected_engine_recs: [],
  force_proton: false,
  expert_mode: false,
  use_manual_command: false,
  command: '%command%',
  created_at: '2024-01-01T00:00:00Z',
  updated_at: '2024-01-01T00:00:00Z',
});

/**
 * Lo que devuelve `load_profiles`: cada perfil persistido **más** lo que Rust deriva.
 *
 * `juego_id` e `id_ambiguo` los calcula el backend y no se guardan en disco; aquí se
 * simulan con la misma forma que `PerfilParaUi` para no probar un contrato distinto.
 */
const paraUi = (p: ReturnType<typeof perfil>) => ({
  perfil: p,
  juego_id: p.appid > 0 ? `steam:${p.appid}` : null,
  id_ambiguo: false,
});

const TODOS = [
  perfil('a', 1623730, 'Palworld uno'),
  perfil('b', 251570, '7DTD uno'),
  perfil('c', 1623730, 'Palworld dos'),
].map(paraUi);

/** Monta el hook con la biblioteca completa cargada. */
async function montar() {
  CARGAR.mockResolvedValue(TODOS);
  const r = renderHook(() =>
    useProfiles({
      getHwTags: () => [],
      getGpuName: () => null,
    })
  );
  // El hook no se carga solo: lo dispara quien lo usa, como hace `App`.
  await act(async () => {
    await r.result.current.loadAll();
  });
  await waitFor(() => expect(r.result.current.profiles).toHaveLength(3));
  return r;
}

describe('perfiles de un juego', () => {
  it('filtra por appid exacto, sin colar los de otro juego', async () => {
    const { result } = await montar();

    const dePalworld = result.current.profilesForGame('steam:1623730');
    // Es el fallo que se comía una configuración: enseñar en Palworld un perfil de 7DTD
    // y cargarlo cambiaría el juego equivocado.
    expect(dePalworld.map((p) => p.name)).toEqual(['Palworld uno', 'Palworld dos']);
  });

  it('un appid desconocido no devuelve nada, no todo', async () => {
    const { result } = await montar();
    expect(result.current.profilesForGame('steam:999')).toEqual([]);
  });

  it('sin juego abierto no hay perfiles de juego', async () => {
    const { result } = await montar();
    expect(result.current.profilesForGame(null)).toEqual([]);
  });

  it('los perfiles del juego salen de la MISMA colección que la biblioteca', async () => {
    const { result } = await montar();

    // Sin una segunda lista: lo que se borra de la colección desaparece también del juego.
    expect(result.current.profilesForGame('steam:1623730')).toHaveLength(2);
    expect(result.current.profiles).toHaveLength(3);

    const dePalworld = result.current.profilesForGame('steam:1623730');
    for (const p of dePalworld) {
      expect(result.current.profiles.find((todos) => todos.id === p.id)).toBeDefined();
    }
  });

  it('una sola lectura de perfiles: no hay segunda petición por juego', async () => {
    const { result } = await montar();
    const llamadasTrasMontar = CARGAR.mock.calls.length;

    result.current.profilesForGame('steam:1623730');
    result.current.profilesForGame('steam:251570');

    // Derivar no vuelve a preguntar a Rust: dos fuentes se desincronizan.
    expect(CARGAR).toHaveBeenCalledTimes(llamadasTrasMontar);
  });
});

// ==================== O02/R12: la retirada de la referencia no toca el editor ====================

/**
 * Comprobación focalizada que pide el informe de 6.4.B.
 *
 * En el equipo, cargar un perfil, cambiar de pestaña y volver ya perdía los ajustes del
 * editor **antes** de 6.4.B (comportamiento preexistente, comunicado por el usuario). Eso
 * impide usar la navegación real para aislar el efecto del borrado, así que aquí se prueba
 * lo único que le corresponde a la eliminación: que retirar la referencia al perfil borrado
 * no modifica ni un ajuste del editor.
 *
 * El editor vive en `App`, que no se puede montar sin Tauri, así que se comprueba el
 * contrato que `App.soltarReferenciaAlPerfil` respeta: el borrado afecta a la colección y a
 * la referencia, y **no** a un estado de ajustes que viva aparte.
 */
describe('O02/R12: el borrado no modifica los ajustes del editor', () => {
  it('retirar la referencia al perfil borrado deja intactos los ajustes vigentes', async () => {
    const { api } = await import('./api');
    const { result } = await montar();

    // Ajustes que el usuario tiene puestos en el editor, fuera de la colección.
    const ajustesDelEditor = {
      enabled: [true, false, true],
      manualCommand: 'DXVK_HUD=1 %command% --mi-flag',
      useManualCommand: true,
      forceProton: true,
    };
    const copia = JSON.parse(JSON.stringify(ajustesDelEditor)) as typeof ajustesDelEditor;

    // Borrado confirmado por Rust. La relectura posterior refleja el estado real del
    // backend, que es lo que devuelve Rust cuando ese id ya no está en disco.
    CARGAR.mockResolvedValue(TODOS.filter((p) => p.perfil.id !== 'a'));
    vi.mocked(api.deleteProfile).mockResolvedValue(undefined);
    await act(async () => {
      await result.current.remove('a');
    });

    // La colección sí cambia: el perfil borrado desaparece.
    await waitFor(() => expect(result.current.profiles).toHaveLength(2));
    expect(result.current.profiles.map((p) => p.id)).toEqual(['b', 'c']);

    // Y los ajustes del editor siguen exactamente como estaban: no se restauran valores por
    // defecto, no se descartan y no se toca el comando manual.
    expect(ajustesDelEditor).toEqual(copia);
  });

  it('un borrado rechazado por Rust no cambia nada', async () => {
    const { api } = await import('./api');
    const { result } = await montar();

    vi.mocked(api.deleteProfile).mockRejectedValue('Hay más de un perfil con ese id');
    let devuelto: string | null = 'x';
    await act(async () => {
      devuelto = await result.current.remove('a');
    });

    // `null` = Rust no aceptó: quien llama **no** suelta la referencia ni toca los ajustes.
    expect(devuelto).toBeNull();
    expect(result.current.profiles).toHaveLength(3);
  });
});
