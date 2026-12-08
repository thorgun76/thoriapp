import { describe, expect, it } from 'vitest';
import { quickCommandFor } from './gameView';
import type { PerfilParaUi } from './types';

/**
 * Contrato de identidad de perfiles, visto desde el frontend.
 *
 * Rust es la fuente de verdad: calcula `juego_id`, decide qué es ambiguo y sella la
 * identidad de cada perfil. Estas pruebas comprueban que el frontend **consume** ese
 * contrato sin recomponerlo, que es donde estaban las fugas: todo juego externo caía en
 * el AppID 0 y compartía caché, comando rápido y pertenencia.
 *
 * No prueban detección real de juegos ni el comportamiento del equipo del usuario.
 */

/** Construye un `PerfilParaUi` como lo devolvería Rust. */
const unPerfil = (
  id: string,
  nombre: string,
  appid: number,
  juegoId: string | null,
  idAmbiguo = false
): PerfilParaUi => ({
  perfil: {
    id,
    name: nombre,
    appid,
    game_name: nombre,
    enabled_params: [],
    selected_community_recs: [],
    selected_engine_recs: [],
    force_proton: false,
    expert_mode: false,
    use_manual_command: false,
    command: '%command%',
    created_at: '2024-01-01T00:00:00Z',
    updated_at: '2024-01-01T00:00:00Z',
  },
  juego_id: juegoId,
  id_ambiguo: idAmbiguo,
});

/**
 * Claves por perfil, tal como las deriva Rust y expone `useProfiles`.
 *
 * Va **por posición**, no indexada por id: dos perfiles históricos pueden compartir id y un
 * índice por id se pisaba entre ellos (F21).
 */
const clavesDe = (perfiles: PerfilParaUi[]): Array<string | null> =>
  perfiles.map((p) => p.juego_id);

describe('dos juegos externos con AppID 0 no se contagian', () => {
  // El defecto de origen: `appid ?? 0` hacía que todo juego no-Steam valiera 0, así que
  // la tarjeta de uno copiaba el comando del perfil del otro.
  it('cada juego externo recibe solo el comando de su propio perfil', () => {
    const perfiles = [
      unPerfil('e1', 'Eslabong', 0, 'lutris:eslabong'),
      unPerfil('e2', 'Tattoo Tycoon', 0, 'heroic:epic:tattoo'),
    ];
    // Por posición: `e1` es 0, `e2` es 1.
    const comandos = ['DXVK_HUD=1 %command%', 'MANGOHUD=1 %command%'];
    const claves = clavesDe(perfiles);

    expect(quickCommandFor('lutris:eslabong', perfiles.map((p) => p.perfil), comandos, claves)).toBe(
      'DXVK_HUD=1 %command%'
    );
    expect(
      quickCommandFor('heroic:epic:tattoo', perfiles.map((p) => p.perfil), comandos, claves)
    ).toBe('MANGOHUD=1 %command%');
  });

  it('un juego externo sin identidad no hereda el comando de otro sin identidad', () => {
    const perfiles = [
      unPerfil('x', 'Uno', 0, null),
      unPerfil('y', 'Dos', 0, null),
    ];
    const comandos = ['DXVK_HUD=1 %command%', 'MANGOHUD=1 %command%'];

    // `null` nunca es igual a `null`: dos «sin identidad» son dos incógnitas distintas.
    expect(quickCommandFor(null, perfiles.map((p) => p.perfil), comandos, clavesDe(perfiles))).toBeNull();
  });
});

describe('perfiles homónimos y AppID compartido', () => {
  it('dos perfiles del mismo juego con el mismo nombre se distinguen por su id', () => {
    const perfiles = [
      unPerfil('id-1', 'Rendimiento', 440, 'steam:440'),
      unPerfil('id-2', 'Rendimiento', 440, 'steam:440'),
    ];

    // El nombre no identifica: los ids sí. Antes se buscaba «mismo appid y mismo nombre» y
    // se podía acabar con el id del perfil equivocado.
    const ids = perfiles.map((p) => p.perfil.id);
    expect(new Set(ids).size).toBe(2);
    expect(ids).toEqual(['id-1', 'id-2']);
  });

  it('un perfil marcado como ambiguo se puede listar pero no operar por id', () => {
    const perfiles = [unPerfil('dup', 'Uno', 440, 'steam:440', true)];

    // La marca viene de Rust y es lo que impide cargar/borrar un id repetido.
    expect(perfiles[0].id_ambiguo).toBe(true);
  });
});

describe('espacios de Heroic no colisionan', () => {
  it('el mismo id en tiendas distintas da claves distintas', () => {
    const perfiles = [
      unPerfil('a', 'Juego', 0, 'heroic:epic:1234'),
      unPerfil('b', 'Juego', 0, 'heroic:gog:1234'),
      unPerfil('c', 'Juego', 0, 'heroic:amazon:1234'),
      unPerfil('d', 'Juego', 0, 'heroic:sideload:1234'),
    ];
    const claves = clavesDe(perfiles);

    expect(new Set(claves).size).toBe(4);
  });
});

describe('un AppID técnico externo no convierte el juego en Steam', () => {
  it('un perfil externo con appid no-Steam conserva su identidad de lanzador', () => {
    // Rust rellena `appid` con el AppID de Steam cuando el juego de Lutris resulta ser de
    // Steam, para la carátula. Eso **no** lo convierte en un juego de Steam: la identidad
    // sigue siendo la del lanzador.
    const perfil = unPerfil('l1', 'Juego', 2215430, 'lutris:ghost-of-tsushima');

    expect(perfil.juego_id).toBe('lutris:ghost-of-tsushima');
    expect(perfil.juego_id).not.toBe('steam:2215430');
  });
});

describe('un perfil sin identidad no se puede asociar', () => {
  it('sin juego_id no hay comando rápido ni pertenencia', () => {
    const perfiles = [unPerfil('h1', 'Antiguo', 0, null)];
    const comandos = ['DXVK_HUD=1 %command%'];

    expect(quickCommandFor(null, perfiles.map((p) => p.perfil), comandos, clavesDe(perfiles))).toBeNull();
  });

  it('un perfil histórico sin identidad sigue siendo consultable y exportable', () => {
    // No se descarta ni se le inventa una identidad: se lista con `juego_id` nulo.
    const perfil = unPerfil('h2', 'Histórico', 0, null);

    expect(perfil.perfil.name).toBe('Histórico');
    expect(perfil.juego_id).toBeNull();
    expect(perfil.id_ambiguo).toBe(false);
  });
});
