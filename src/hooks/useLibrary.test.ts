import { translator } from '../i18n/recursos';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, renderHook } from '@testing-library/react';
import * as dedupe from '../lib/dedupe';
import {
  api,
  type CoberturaDeFuenteIpc,
  type RawExternalGame,
  type ReescaneoDeBibliotecaIpc,
} from '../lib/api';
import {
  AVISO_COBERTURA_LIMITADA,
  AVISO_FALLO_IPC,
  AVISO_FALLO_PROCESAMIENTO,
  aplicarFalloIpc,
  aplicarFalloPreparacion,
  aplicarFalloProcesamiento,
  aplicarReescaneo,
  derivaDeBiblioteca,
  estadoInicialDeFuentes,
  publicarEstado,
  resumenDeEstado,
  useLibrary,
  type EstadoDeFuentes,
  type FuenteInstalada,
} from './useLibrary';
import type { Game } from '../lib/types';

afterEach(cleanup);

beforeEach(() => {
  vi.restoreAllMocks();
});

// ==================== [INC-06.B.2.1] Reescaneo integral: transiciones puras ====================

function steamIpc(appid: number, name: string): ReescaneoDeBibliotecaIpc['steam']['juegos'][number] {
  return {
    appid,
    name,
    install_dir: null,
    identidad: { tipo: 'steam', appid },
    juego_id: `steam:${appid}`,
  };
}

function externoIpc(id: string, name: string, launcher: 'lutris' | 'heroic' | 'heronite'): RawExternalGame {
  return {
    name,
    launcher,
    install_path: '',
    appid: null,
    cover_key: id,
    juego_id: `${launcher}:${id}`,
    identidad: { tipo: 'externo', lanzador: launcher, id },
  };
}

function fuente<T>(
  cobertura: CoberturaDeFuenteIpc,
  juegos: T[] = [],
  motivo?: string
): { juegos: T[]; cobertura: CoberturaDeFuenteIpc; motivo?: string } {
  return motivo === undefined ? { juegos, cobertura } : { juegos, cobertura, motivo };
}

/**
 * Respuesta válida cuyas fuentes no indicadas quedan **en su valor por defecto**: `completa`
 * vacía sustituiría y borraría lo aceptado, así que para conservar se usan `completa` con la
 * misma lista o `parcial`. `respuestaCon` fija las cuatro fuentes explícitamente.
 */
function respuesta(
  parcial: Partial<ReescaneoDeBibliotecaIpc>
): ReescaneoDeBibliotecaIpc {
  return {
    steam: fuente('completa', []),
    lutris: fuente('completa', []),
    heroic: fuente('completa', []),
    heronite: fuente('completa', []),
    ...parcial,
  };
}

/** Respuesta donde las fuentes no indicadas quedan `parcial`: no sustituyen nada. */
function respuestaQueConserva(
  parcial: Partial<ReescaneoDeBibliotecaIpc>
): ReescaneoDeBibliotecaIpc {
  return {
    steam: fuente('parcial'),
    lutris: fuente('parcial'),
    heroic: fuente('parcial'),
    heronite: fuente('parcial'),
    ...parcial,
  };
}

const TODAS_COMPLETAS: Record<FuenteInstalada, CoberturaDeFuenteIpc> = {
  steam: 'completa',
  lutris: 'completa',
  heroic: 'completa',
  heronite: 'completa',
};

/** Estado de partida con una lista aceptada distinta en cada fuente. */
function estadoConDatos(): EstadoDeFuentes {
  return aplicarReescaneo(
    estadoInicialDeFuentes(),
    respuesta({
      steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
      lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
      heroic: fuente('completa', [externoIpc('h1', 'Heroic Uno', 'heroic'), externoIpc('h2', 'Heroic Dos', 'heroic')]),
      heronite: fuente('completa', [externoIpc('r1', 'Heronite Uno', 'heronite')]),
    })
  );
}

function nombres(lista: Game[]): string[] {
  return lista.map((g) => g.name);
}

describe('[INC-06.B.2.1] estadoInicialDeFuentes', () => {
  it('nace sin datos aceptados, sin última cobertura y sin fallo', () => {
    const e = estadoInicialDeFuentes();
    expect(e.aceptado).toEqual({ steam: [], lutris: [], heroic: [], heronite: [] });
    expect(e.ultima).toBeNull();
    expect(e.falloIpc).toBe(false);
    const d = derivaDeBiblioteca(e);
    expect(d.vacioConfirmado).toBe(false);
    expect(d.coberturaLimitada).toBe(false);
    expect(d.avisoDeCobertura).toBeNull();
  });
});

describe('[INC-06.B.2.1] aplicarReescaneo: sustitución independiente por fuente', () => {
  it('completa sustituye solo la lista de esa fuente y conserva las otras tres', () => {
    const antes = estadoConDatos();
    const despues = aplicarReescaneo(
      antes,
      respuestaQueConserva({
        heroic: fuente('completa', [externoIpc('h9', 'Heroic Nuevo', 'heroic')]),
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heronite: fuente('completa', [externoIpc('r1', 'Heronite Uno', 'heronite')]),
      })
    );
    expect(nombres(despues.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(nombres(despues.aceptado.lutris)).toEqual(['Lutris Uno']);
    expect(nombres(despues.aceptado.heroic)).toEqual(['Heroic Nuevo']);
    expect(nombres(despues.aceptado.heronite)).toEqual(['Heronite Uno']);
    expect(despues.ultima).toEqual(TODAS_COMPLETAS);
    expect(antes.aceptado.heroic.map((g) => g.name)).toEqual(['Heroic Uno', 'Heroic Dos']);
  });

  it('ausente vacía solo su fuente: es ausencia acreditada, no error', () => {
    const antes = estadoConDatos();
    const despues = aplicarReescaneo(
      antes,
      respuestaQueConserva({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heroic: fuente('ausente'),
        heronite: fuente('completa', [externoIpc('r1', 'Heronite Uno', 'heronite')]),
      })
    );
    expect(despues.aceptado.heroic).toEqual([]);
    expect(nombres(despues.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(nombres(despues.aceptado.lutris)).toEqual(['Lutris Uno']);
    expect(nombres(despues.aceptado.heronite)).toEqual(['Heronite Uno']);
    expect(despues.ultima).toEqual({ ...TODAS_COMPLETAS, heroic: 'ausente' });
    expect(resumenDeEstado(despues).coberturaLimitada).toBe(false);
  });

  it('completa sustituye Steam por la lista nueva', () => {
    const antes = estadoConDatos();
    const despues = aplicarReescaneo(
      antes,
      respuestaQueConserva({ steam: fuente('completa', [steamIpc(7, 'Steam Siete')]) })
    );
    expect(nombres(despues.aceptado.steam)).toEqual(['Steam Siete']);
    const g = despues.aceptado.steam[0];
    expect(g).toEqual({
      appid: 7,
      name: 'Steam Siete',
      installed: true,
      launcher: 'steam',
      juego_id: 'steam:7',
      identidad: { tipo: 'steam', appid: 7 },
    });
  });

  it('C-B18 ausencia de todas las fuentes sin juegos: vacío confirmado', () => {
    const e = aplicarReescaneo(estadoInicialDeFuentes(), respuesta({
      steam: fuente('ausente'),
      lutris: fuente('ausente'),
      heroic: fuente('ausente'),
      heronite: fuente('ausente'),
    }));
    const r = resumenDeEstado(e);
    expect(r).toMatchObject({
      steam: 0,
      externosVisibles: 0,
      totalVisible: 0,
      vacioConfirmado: true,
      coberturaLimitada: false,
      falloIpc: false,
    });
    expect(derivaDeBiblioteca(e).avisoDeCobertura).toBeNull();
  });
});

describe('[INC-06.B.2.1] aplicarReescaneo: cobertura parcial o no disponible', () => {
  it.each<CoberturaDeFuenteIpc>(['parcial', 'no_disponible'])(
    '%s conserva las cuatro listas aceptadas y no incorpora sus juegos',
    (cobertura) => {
      const antes = estadoConDatos();
      const despues = aplicarReescaneo(
        antes,
        respuesta({
          steam: fuente(cobertura, [steamIpc(50, 'Steam Parcial')], 'lectura a medias'),
          lutris: fuente(cobertura, [externoIpc('l9', 'Lutris Parcial', 'lutris')], 'x'),
          heroic: fuente(cobertura, [externoIpc('h9', 'Heroic Parcial', 'heroic')], 'x'),
          heronite: fuente(cobertura, [externoIpc('r9', 'Heronite Parcial', 'heronite')], 'x'),
        })
      );
      expect(nombres(despues.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
      expect(nombres(despues.aceptado.lutris)).toEqual(['Lutris Uno']);
      expect(nombres(despues.aceptado.heroic)).toEqual(['Heroic Uno', 'Heroic Dos']);
      expect(nombres(despues.aceptado.heronite)).toEqual(['Heronite Uno']);
      expect(despues.ultima).toEqual({
        steam: cobertura,
        lutris: cobertura,
        heroic: cobertura,
        heronite: cobertura,
      });
      expect(derivaDeBiblioteca(despues).coberturaLimitada).toBe(true);
    }
  );

  it('B42: Steam parcial con un juego distinto conserva los tres aceptados y el resumen cuenta tres', () => {
    const antes = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(10, 'Alfa'), steamIpc(20, 'Beta'), steamIpc(30, 'Gamma')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
      })
    );
    expect(resumenDeEstado(antes).steam).toBe(3);

    const parcial = respuesta({
      steam: fuente('parcial', [steamIpc(99, 'Desconocido')], 'faltan manifiestos'),
      lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
    });
    const despues = aplicarReescaneo(antes, parcial);
    expect(nombres(despues.aceptado.steam)).toEqual(['Alfa', 'Beta', 'Gamma']);
    const r = resumenDeEstado(despues);
    expect(r.steam).toBe(3);
    expect(r.totalVisible).toBe(4);
    expect(r.coberturaLimitada).toBe(true);
    // El resumen sale de los aceptados, no de `r.steam.juegos.length` (1).
    expect(parcial.steam.juegos).toHaveLength(1);
  });

  it('parcial con lista de una fuente vacía no borra lo aceptado', () => {
    const antes = estadoConDatos();
    const despues = aplicarReescaneo(
      antes,
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heroic: fuente('parcial', [], 'faltan datos'),
        heronite: fuente('completa', [externoIpc('r1', 'Heronite Uno', 'heronite')]),
      })
    );
    expect(nombres(despues.aceptado.heroic)).toEqual(['Heroic Uno', 'Heroic Dos']);
  });

  it('primera consulta incompleta: no hay nada que conservar y no se afirma vacío', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('parcial', [steamIpc(1, 'Leído a medias')], 'x'),
        lutris: fuente('no_disponible', [], 'sin lutris'),
      })
    );
    expect(e.aceptado).toEqual({ steam: [], lutris: [], heroic: [], heronite: [] });
    const r = resumenDeEstado(e);
    expect(r.totalVisible).toBe(0);
    expect(r.vacioConfirmado).toBe(false);
    expect(r.coberturaLimitada).toBe(true);
    const d = derivaDeBiblioteca(e);
    expect(d.avisoDeCobertura).toBe(AVISO_COBERTURA_LIMITADA);
  });

  it('solo Steam parcial con lista vacía y el resto completa vacías: no es vacío confirmado', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({ steam: fuente('no_disponible', [], 'steam ilegible') })
    );
    const r = resumenDeEstado(e);
    expect(r.totalVisible).toBe(0);
    expect(r.vacioConfirmado).toBe(false);
    expect(r.coberturaLimitada).toBe(true);
  });
});

describe('[INC-06.B.2.1] aplicarFalloIpc', () => {
  it('conserva las cuatro listas y la última cobertura y marca falloIpc', () => {
    const antes = estadoConDatos();
    const despues = aplicarFalloIpc(antes);
    expect(despues.aceptado).toBe(antes.aceptado);
    expect(despues.aceptado).toEqual(antes.aceptado);
    expect(despues.ultima).toEqual(TODAS_COMPLETAS);
    expect(despues.falloIpc).toBe(true);
    const r = resumenDeEstado(despues);
    expect(r.steam).toBe(2);
    expect(r.externosVisibles).toBe(4);
    expect(r.totalVisible).toBe(6);
    expect(r.falloIpc).toBe(true);
    expect(r.vacioConfirmado).toBe(false);
    expect(derivaDeBiblioteca(despues).avisoDeCobertura).toBe(AVISO_FALLO_IPC);
  });

  it('error IPC después de vacío confirmado: deja de afirmar vacío y avisa del fallo', () => {
    const vacio = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('ausente'),
        lutris: fuente('ausente'),
        heroic: fuente('ausente'),
        heronite: fuente('ausente'),
      })
    );
    expect(resumenDeEstado(vacio).vacioConfirmado).toBe(true);
    const fallo = aplicarFalloIpc(vacio);
    expect(fallo.aceptado).toEqual(vacio.aceptado);
    expect(fallo.ultima).toEqual(vacio.ultima);
    const r = resumenDeEstado(fallo);
    expect(r.falloIpc).toBe(true);
    expect(r.vacioConfirmado).toBe(false);
    expect(derivaDeBiblioteca(fallo).avisoDeCobertura).toBe(AVISO_FALLO_IPC);
  });

  it('error sobre el estado inicial no inventa datos', () => {
    const fallo = aplicarFalloIpc(estadoInicialDeFuentes());
    expect(fallo.ultima).toBeNull();
    expect(fallo.falloIpc).toBe(true);
    expect(resumenDeEstado(fallo).vacioConfirmado).toBe(false);
  });
});

describe('[INC-06.B.2.1] recuperación tras fallo o limitación', () => {
  it('respuesta válida completa posterior limpia falloIpc y avisa de nada', () => {
    const conDatos = estadoConDatos();
    const fallo = aplicarFalloIpc(conDatos);
    const recuperado = aplicarReescaneo(
      fallo,
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heroic: fuente('completa', []),
        heronite: fuente('ausente'),
      })
    );
    expect(recuperado.falloIpc).toBe(false);
    expect(recuperado.ultima).toEqual({
      steam: 'completa',
      lutris: 'completa',
      heroic: 'completa',
      heronite: 'ausente',
    });
    const d = derivaDeBiblioteca(recuperado);
    expect(d.coberturaLimitada).toBe(false);
    expect(d.avisoDeCobertura).toBeNull();
    const r = resumenDeEstado(recuperado);
    expect(r.falloIpc).toBe(false);
    expect(r.totalVisible).toBe(2);
    expect(r.porLauncher).toEqual({ steam: 1, lutris: 1, heroic: 0, heronite: 0 });
  });

  it('respuesta válida parcial posterior limpia falloIpc pero sigue avisando de cobertura limitada', () => {
    const fallo = aplicarFalloIpc(estadoConDatos());
    const recuperado = aplicarReescaneo(
      fallo,
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heroic: fuente('parcial', [externoIpc('h9', 'No debe entrar', 'heroic')], 'x'),
        heronite: fuente('completa', [externoIpc('r1', 'Heronite Uno', 'heronite')]),
      })
    );
    expect(recuperado.falloIpc).toBe(false);
    expect(recuperado.ultima?.heroic).toBe('parcial');
    const d = derivaDeBiblioteca(recuperado);
    expect(d.coberturaLimitada).toBe(true);
    expect(d.avisoDeCobertura).toBe(AVISO_COBERTURA_LIMITADA);
    // Heroic conserva la lista anterior («Heroic Uno», «Heroic Dos»), no la parcial.
    expect(nombres(recuperado.aceptado.heroic)).toEqual(['Heroic Uno', 'Heroic Dos']);
    // visible: 2 Steam + 1 lutris + 2 heroic (ninguno duplica Steam) + 1 heronite = 6
    expect(resumenDeEstado(recuperado).totalVisible).toBe(6);
  });
});

describe('[INC-06.B.2.1] deduplicación contra Steam y orden recibido', () => {
  it('la deduplicación es solo dedupeAgainstSteam y conserva el orden de cada fuente', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        // Rust entrega las listas en su orden; React las conserva tal cual.
        steam: fuente('completa', [steamIpc(100, 'Zeta'), steamIpc(200, 'Alfa')]),
        lutris: fuente('completa', [
          externoIpc('l2', 'Lutris Segundo', 'lutris'),
          { ...externoIpc('l1', 'Otro Nombre', 'lutris'), appid: 100 }, // mismo appid que «Zeta»
          externoIpc('l3', 'Zeta', 'lutris'), // mismo título que «Zeta»
          externoIpc('l4', 'Lutris Primero', 'lutris'),
        ]),
        heroic: fuente('completa', [
          externoIpc('h1', 'Heroic Uno', 'heroic'),
          externoIpc('h2', 'Heroic Dos', 'heroic'),
        ]),
        heronite: fuente('completa', [
          externoIpc('r1', 'Heroic Uno', 'heronite'), // mismo título que uno externo: NO se dedupe entre externos
        ]),
      })
    );
    expect(nombres(e.aceptado.steam)).toEqual(['Zeta', 'Alfa']);
    // Las listas aceptadas conservan el orden recibido (con los duplicados aún dentro).
    expect(nombres(e.aceptado.lutris)).toEqual([
      'Lutris Segundo',
      'Otro Nombre',
      'Zeta',
      'Lutris Primero',
    ]);
    const d = derivaDeBiblioteca(e);
    // Ocultos: «Otro Nombre» (appid 100) y «Zeta» (título de Steam). El resto, en orden de fuente.
    expect(nombres(d.externosVisibles)).toEqual([
      'Lutris Segundo',
      'Lutris Primero',
      'Heroic Uno',
      'Heroic Dos',
      'Heroic Uno', // Heronite conserva su «Heroic Uno»: entre externos no se deduplica
    ]);
    expect(d.duplicadosOcultos).toBe(2);
    expect(d.porLauncher).toEqual({ steam: 2, lutris: 2, heroic: 2, heronite: 1 });
    expect(d.totalVisible).toBe(2 + 5);
  });

  it('el reescaneo no reordena las listas aceptadas', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(9, 'Zeta'), steamIpc(3, 'Beta'), steamIpc(5, 'Alfa')]),
        lutris: fuente('completa', [
          externoIpc('l3', 'Zeta Externo', 'lutris'),
          externoIpc('l1', 'Alfa Externo', 'lutris'),
          externoIpc('l2', 'Beta Externo', 'lutris'),
        ]),
      })
    );
    expect(nombres(e.aceptado.steam)).toEqual(['Zeta', 'Beta', 'Alfa']);
    expect(nombres(e.aceptado.lutris)).toEqual(['Zeta Externo', 'Alfa Externo', 'Beta Externo']);
    expect(nombres(derivaDeBiblioteca(e).externosVisibles)).toEqual([
      'Zeta Externo',
      'Alfa Externo',
      'Beta Externo',
    ]);
  });

  it('Steam parcial no se usa para deduplicar contra externos', () => {
    const antes = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({ steam: fuente('completa', [steamIpc(1, 'Uno')]) })
    );
    const despues = aplicarReescaneo(
      antes,
      respuesta({
        steam: fuente('parcial', [steamIpc(2, 'Dos')], 'x'),
        lutris: fuente('completa', [externoIpc('l2', 'Dos', 'lutris')]),
      })
    );
    // 'Dos' de Lutris no se oculta: el Steam aceptado es solo «Uno».
    expect(nombres(derivaDeBiblioteca(despues).externosVisibles)).toEqual(['Dos']);
    expect(resumenDeEstado(despues)).toMatchObject({ steam: 1, externosVisibles: 1, totalVisible: 2 });
  });
});

describe('[INC-06.B.2.1] derivaDeBiblioteca y resumenDeEstado: contadores y desglose', () => {
  it('cuenta Steam aceptado y externos visibles por lanzador con cantidades distintas', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Uno'), steamIpc(2, 'Dos'), steamIpc(3, 'Tres')]),
        lutris: fuente('completa', [
          externoIpc('l1', 'Lutris Uno', 'lutris'),
          externoIpc('l2', 'Lutris Dos', 'lutris'),
          externoIpc('l3', 'Lutris Tres', 'lutris'),
          externoIpc('l4', 'Lutris Cuatro', 'lutris'),
        ]),
        heroic: fuente('completa', [
          externoIpc('h1', 'Heroic Uno', 'heroic'),
          externoIpc('h2', 'Heroic Dos', 'heroic'),
          externoIpc('h3', 'Dos', 'heroic'), // duplicado de Steam por título: se oculta
        ]),
        heronite: fuente('completa', [externoIpc('r1', 'Heronite Uno', 'heronite')]),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.porLauncher).toEqual({ steam: 3, lutris: 4, heroic: 2, heronite: 1 });
    expect(d.externosAceptados).toHaveLength(4 + 3 + 1);
    expect(d.externosVisibles).toHaveLength(4 + 2 + 1);
    expect(d.duplicadosOcultos).toBe(1);
    expect(d.totalVisible).toBe(3 + 7);
    expect(d.vacioConfirmado).toBe(false);
    expect(d.coberturaLimitada).toBe(false);
    expect(d.avisoDeCobertura).toBeNull();

    const r = resumenDeEstado(e);
    expect(r).toEqual({
      steam: 3,
      externosVisibles: 7,
      porLauncher: { steam: 3, lutris: 4, heroic: 2, heronite: 1 },
      totalVisible: 10,
      vacioConfirmado: false,
      coberturaLimitada: false,
      falloIpc: false,
      falloProcesamiento: false,
      falloPreparacion: false,
      externosAceptados: 8,
    });
  });

  it('el resumen no depende de los juegos de una fuente parcial ni de las listas no visibles', () => {
    const antes = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        heroic: fuente('completa', [
          externoIpc('h1', 'Heroic Uno', 'heroic'),
          externoIpc('h2', 'Heroic Dos', 'heroic'),
        ]),
      })
    );
    const despues = aplicarReescaneo(
      antes,
      respuestaQueConserva({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        lutris: fuente('ausente'),
        heroic: fuente('parcial', [
          externoIpc('h3', 'Heroic Tres', 'heroic'),
          externoIpc('h4', 'Heroic Cuatro', 'heroic'),
          externoIpc('h5', 'Heroic Cinco', 'heroic'),
        ], 'x'),
      })
    );
    const r = resumenDeEstado(despues);
    expect(r).toMatchObject({
      steam: 2,
      externosVisibles: 2,
      porLauncher: { steam: 2, lutris: 0, heroic: 2, heronite: 0 },
      totalVisible: 4,
      coberturaLimitada: true,
      vacioConfirmado: false,
    });
  });

  it('vacío confirmado exige las cuatro fuentes en completa o ausente sin nada visible', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa'),
        lutris: fuente('ausente'),
        heroic: fuente('completa'),
        heronite: fuente('ausente'),
      })
    );
    expect(resumenDeEstado(e).vacioConfirmado).toBe(true);
    expect(derivaDeBiblioteca(e).totalVisible).toBe(0);
  });
});

// ==================== [INC-06.B.2.1] Hook: aplicación síncrona aislada ====================

describe('[INC-06.B.2.1] useLibrary: aplicarInstalado y registrarFalloInstalado', () => {
  const rCompleta = respuesta({
    steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
    lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
  });

  it('aplicarInstalado devuelve el resumen síncrono sin esperar a un render posterior', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    // Dentro de `act` pero leído antes de que termine (antes de cualquier render posterior).
    let resumen!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      resumen = result.current.aplicarInstalado(rCompleta);
    });
    expect(resumen).toEqual({
      steam: 2,
      externosVisibles: 1,
      porLauncher: { steam: 2, lutris: 1, heroic: 0, heronite: 0 },
      totalVisible: 3,
      vacioConfirmado: false,
      coberturaLimitada: false,
      falloIpc: false,
      falloProcesamiento: false,
      falloPreparacion: false,
      externosAceptados: 1,
    });
    // El resumen es el del estado que el render recibe después, con el mismo objeto aceptado.
    expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(resumenDeEstado(result.current.fuentes)).toEqual(resumen);
    // [INC-06.B.2.2] La biblioteca es la derivada del estado aplicado: este hook ya no
    // tiene listas propias ni bandera de actividad.
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(result.current.externalGames.map((g) => g.name)).toEqual(['Lutris Uno']);
    expect('scanningLaunchers' in result.current).toBe(false);
  });

  it('registrarFalloInstalado también es síncrono y conserva lo publicado justo antes', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompleta);
    });
    let fallo!: ReturnType<typeof result.current.registrarFalloInstalado>;
    act(() => {
      fallo = result.current.registrarFalloInstalado();
    });
    expect(fallo).toMatchObject({
      steam: 2,
      externosVisibles: 1,
      porLauncher: { steam: 2, lutris: 1, heroic: 0, heronite: 0 },
      totalVisible: 3,
      falloIpc: true,
      coberturaLimitada: false,
      vacioConfirmado: false,
    });
  });

  it('B42 en el hook: parcial tras tres aceptados conserva tres y el resumen síncrono cuenta tres', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(
        respuesta({
          steam: fuente('completa', [steamIpc(10, 'Alfa'), steamIpc(20, 'Beta'), steamIpc(30, 'Gamma')]),
          lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      );
    });
    // B48: la segunda aplicación y sus comprobaciones van dentro de un `act` síncrono y se
    // leen antes de que termine (antes de cualquier render posterior).
    act(() => {
      const resumen = result.current.aplicarInstalado(
        respuesta({
          steam: fuente('parcial', [steamIpc(99, 'Desconocido')], 'x'),
          lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      );
      expect(resumen.steam).toBe(3);
      expect(resumen.externosVisibles).toBe(1);
      expect(resumen.totalVisible).toBe(4);
      expect(resumen.coberturaLimitada).toBe(true);
      expect(resumen.vacioConfirmado).toBe(false);
    });
    // Tras el render, los aceptados son los tres anteriores, no el de la respuesta parcial.
    expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Alfa', 'Beta', 'Gamma']);
    expect(nombres(result.current.fuentes.aceptado.lutris)).toEqual(['Lutris Uno']);
    expect(result.current.fuentes.ultima).toEqual({
      steam: 'parcial',
      lutris: 'completa',
      heroic: 'completa',
      heronite: 'completa',
    });
  });

  it('B49: dos transiciones consecutivas en el mismo act usan la ref sincronizada, no el estado del render anterior', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    // Antes del `act` el hook está en el estado inicial (render anterior con steam vacío).
    let primero!: ReturnType<typeof result.current.aplicarInstalado>;
    let segundo!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      // 1) completa: tres Steam y un externo.
      primero = result.current.aplicarInstalado(
        respuesta({
          steam: fuente('completa', [steamIpc(10, 'Alfa'), steamIpc(20, 'Beta'), steamIpc(30, 'Gamma')]),
          lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      );
      // 2) sin render intermedio: Steam parcial con un juego distinto; Lutris completa conserva el externo.
      segundo = result.current.aplicarInstalado(
        respuesta({
          steam: fuente('parcial', [steamIpc(99, 'Desconocido')], 'x'),
          lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      );
      expect(primero).toMatchObject({ steam: 3, externosVisibles: 1, totalVisible: 4, coberturaLimitada: false });
      // Una implementación que partiera del estado capturado por el render (steam vacío)
      // daría 0 Steam y 1 visible: aquí tiene que dar 3 y 4.
      expect(segundo).toMatchObject({
        steam: 3,
        externosVisibles: 1,
        totalVisible: 4,
        coberturaLimitada: true,
        vacioConfirmado: false,
      });
    });
    // Estado React tras el último render: los tres Steam y el externo de la primera transición.
    expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Alfa', 'Beta', 'Gamma']);
    expect(nombres(result.current.fuentes.aceptado.lutris)).toEqual(['Lutris Uno']);
    expect(result.current.fuentes.ultima?.steam).toBe('parcial');
  });

  it('registrarFalloInstalado conserva lo aceptado, marca falloIpc y el siguiente éxito lo limpia', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompleta);
    });
    let fallo!: ReturnType<typeof result.current.registrarFalloInstalado>;
    act(() => {
      fallo = result.current.registrarFalloInstalado();
    });
    expect(fallo).toMatchObject({ steam: 2, externosVisibles: 1, totalVisible: 3, falloIpc: true, vacioConfirmado: false });
    let recuperado!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      recuperado = result.current.aplicarInstalado(
        respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) })
      );
    });
    expect(recuperado).toMatchObject({ steam: 1, externosVisibles: 0, totalVisible: 1, falloIpc: false });
  });

  it('aplicarInstalado es atómico: si la conversión lanza, no aplica nada y la ref no avanza', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompleta);
    });
    const conLutrisRoto = {
      ...rCompleta,
      steam: fuente('completa', [steamIpc(5, 'Steam Cinco')]),
      lutris: {
        cobertura: 'completa',
        juegos: [{ get name(): string { throw new Error('conversión rota'); } } as unknown as RawExternalGame],
      },
    } as ReescaneoDeBibliotecaIpc;
    expect(() => result.current.aplicarInstalado(conLutrisRoto)).toThrow('conversión rota');
    // Nada cambió: un fallo IPC posterior sigue conservando los dos Steam de rCompleta.
    let resumen!: ReturnType<typeof result.current.registrarFalloInstalado>;
    act(() => {
      resumen = result.current.registrarFalloInstalado();
    });
    expect(resumen).toMatchObject({ steam: 2, externosVisibles: 1, totalVisible: 3, falloIpc: true });
    // Y un éxito posterior sigue funcionando.
    let despues!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      despues = result.current.aplicarInstalado(respuesta({ steam: fuente('completa', [steamIpc(8, 'Steam Ocho')]) }));
    });
    expect(despues).toMatchObject({ steam: 1, externosVisibles: 0, falloIpc: false });
  });

  it('B50: si la derivación (dedupeAgainstSteam) lanza tras la conversión, no aplica nada y la ref no avanza', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompleta);
    });
    const estadoAntes = result.current.fuentes;
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    // La conversión ya terminó cuando se llama a la derivación: el spy se dispara después de
    // convertir Steam y todos los externos.
    spy.mockImplementationOnce(() => {
      throw new Error('derivación rota');
    });
    try {
      const respuestaNueva = respuesta({
        steam: fuente('completa', [steamIpc(5, 'Steam Cinco'), steamIpc(6, 'Steam Seis')]),
        lutris: fuente('completa', [externoIpc('l5', 'Lutris Cinco', 'lutris')]),
      });
      let lanzo: unknown;
      act(() => {
        try {
          result.current.aplicarInstalado(respuestaNueva);
        } catch (e) {
          lanzo = e;
        }
      });
      // La excepción es la de la derivación, no la de la conversión.
      expect(lanzo).toBeInstanceOf(Error);
      expect((lanzo as Error).message).toBe('derivación rota');
      expect(spy).toHaveBeenCalledTimes(1);
      // Se deduplicó con lo convertido en la respuesta nueva (2 Steam + 1 externo), no antes.
      const [steamDedupe, externosDedupe] = spy.mock.calls[0];
      expect(steamDedupe.map((g) => g.name)).toEqual(['Steam Cinco', 'Steam Seis']);
      expect(externosDedupe.map((g) => g.name)).toEqual(['Lutris Cinco']);
      // Estado React intacto: misma referencia y mismos datos.
      expect(result.current.fuentes).toBe(estadoAntes);
      expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
      expect(nombres(result.current.fuentes.aceptado.lutris)).toEqual(['Lutris Uno']);
      expect(result.current.fuentes.ultima).toEqual(TODAS_COMPLETAS);
      expect(result.current.fuentes.falloIpc).toBe(false);
    } finally {
      spy.mockRestore();
    }
    // La ref interna tampoco avanzó: una transición posterior que conserva (parcial) sigue
    // viendo los dos Steam y el externo de rCompleta.
    let conserva!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      conserva = result.current.aplicarInstalado(
        respuestaQueConserva({
          steam: fuente('parcial', [steamIpc(77, 'No entra')], 'x'),
          lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
          heroic: fuente('completa', []),
          heronite: fuente('completa', []),
        })
      );
    });
    expect(conserva).toMatchObject({ steam: 2, externosVisibles: 1, totalVisible: 3, coberturaLimitada: true });
    expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
    // Y una respuesta válida posterior se aplica correctamente.
    let despues!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      despues = result.current.aplicarInstalado(
        respuesta({ steam: fuente('completa', [steamIpc(8, 'Steam Ocho')]) })
      );
    });
    expect(despues).toMatchObject({ steam: 1, externosVisibles: 0, totalVisible: 1, falloIpc: false });
    expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Steam Ocho']);
  });

  it('B47: reescanearInstalado llama al nuevo comando y no aplica ni toca el estado', async () => {
    // Respuesta IPC distinta de los datos que ya hay aceptados.
    const respuestaIpc = respuesta({
      steam: fuente('completa', [steamIpc(50, 'Steam Cincuenta'), steamIpc(51, 'Steam Cincuenta y Uno'), steamIpc(52, 'Steam Cincuenta y Dos')]),
      heroic: fuente('completa', [externoIpc('h7', 'Heroic Siete', 'heroic'), externoIpc('h8', 'Heroic Ocho', 'heroic')]),
    });
    const spy = vi.spyOn(api, 'reescaneoDeBiblioteca').mockResolvedValue(respuestaIpc);
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompleta);
    });
    const estadoAntes = result.current.fuentes;
    expect(estadoAntes.aceptado.steam).toHaveLength(2);
    expect(estadoAntes.falloIpc).toBe(false);

    let devuelta: ReescaneoDeBibliotecaIpc | undefined;
    await act(async () => {
      devuelta = await result.current.reescanearInstalado();
    });

    expect(spy).toHaveBeenCalledTimes(1);
    expect(devuelta).toEqual(respuestaIpc);
    // La consulta IPC no aplica ni toca nada: ni listas, ni cobertura, ni fallo, ni referencia.
    expect(result.current.fuentes).toBe(estadoAntes);
    expect(result.current.fuentes.aceptado).toBe(estadoAntes.aceptado);
    expect(nombres(result.current.fuentes.aceptado.steam)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(nombres(result.current.fuentes.aceptado.lutris)).toEqual(['Lutris Uno']);
    expect(result.current.fuentes.aceptado.heroic).toEqual([]);
    expect(result.current.fuentes.ultima).toEqual(TODAS_COMPLETAS);
    expect(result.current.fuentes.falloIpc).toBe(false);
  });
});

// ==================== [INC-06.B.2.2] Hook sin el flujo antiguo ====================
//
// Los siete tests anteriores del describe «useLibrary» cubrían el flujo retirado
// (`loadInitial`, `rescanExternal`, `scanningLaunchers`, avisos propios del hook). Aquí se
// conservan sus garantías sobre la API vigente.

const rCompletaDos = respuesta({
  steam: fuente('completa', [steamIpc(1, 'Soulmask'), steamIpc(2, 'Steam Dos')]),
  lutris: fuente('completa', [externoIpc('l1', 'Soulmask', 'lutris'), externoIpc('l2', 'Star Valor', 'lutris')]),
});

describe('[INC-06.B.2.2] useLibrary: biblioteca derivada del estado de fuentes', () => {
  it('oculta los duplicados de Steam y los cuenta tras aplicar (garantía del antiguo «oculta los duplicados de Steam y los cuenta»)', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompletaDos);
    });
    // Soulmask de Lutris (mismo appid que Steam) queda oculto; Star Valor visible.
    expect(result.current.externalGames.map((g) => g.name)).toEqual(['Star Valor']);
    expect(result.current.hiddenDuplicates).toBe(1);
    expect(result.current.library.map((g) => g.name)).toEqual(['Soulmask', 'Steam Dos']);
    expect(result.current.counts).toEqual({ steam: 2, lutris: 1, heroic: 0, heronite: 0 });
    expect(result.current.derivado.totalVisible).toBe(3);
  });

  it('mantiene estables las identidades de las acciones entre renders (garantía del antiguo «mantiene estable la identidad de loadInitial»)', () => {
    const { result, rerender } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    const fns = {
      reescanearInstalado: result.current.reescanearInstalado,
      aplicarInstalado: result.current.aplicarInstalado,
      registrarFalloInstalado: result.current.registrarFalloInstalado,
      clearSearch: result.current.clearSearch,
      handleQueryChange: result.current.handleQueryChange,
      search: result.current.search,
    };
    act(() => {
      result.current.aplicarInstalado(rCompletaDos);
    });
    rerender();
    expect(result.current.reescanearInstalado).toBe(fns.reescanearInstalado);
    expect(result.current.aplicarInstalado).toBe(fns.aplicarInstalado);
    expect(result.current.registrarFalloInstalado).toBe(fns.registrarFalloInstalado);
    expect(result.current.clearSearch).toBe(fns.clearSearch);
    expect(result.current.handleQueryChange).toBe(fns.handleQueryChange);
    expect(result.current.search).toBe(fns.search);
  });

  it('el hook no llama al IPC por sí mismo: ni al montar ni al aplicar (garantía del antiguo «un solo escaneo al cargar»)', () => {
    const reescaneo = vi.spyOn(api, 'reescaneoDeBiblioteca').mockResolvedValue(respuesta({}));
    const scan = vi.spyOn(api, 'scanLibrary').mockResolvedValue([]);
    const refresh = vi.spyOn(api, 'refreshLibrary').mockResolvedValue([]);
    const external = vi.spyOn(api, 'scanExternalLaunchers').mockResolvedValue([]);
    const { result, rerender } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompletaDos);
    });
    rerender();
    expect(reescaneo).not.toHaveBeenCalled();
    expect(scan).not.toHaveBeenCalled();
    expect(refresh).not.toHaveBeenCalled();
    expect(external).not.toHaveBeenCalled();
  });

  it('el fallo de IPC conserva la biblioteca derivada ya cargada (garantía del antiguo «el re-escaneo manual usa la biblioteca de Steam ya cargada»)', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rCompletaDos);
    });
    act(() => {
      result.current.registrarFalloInstalado();
    });
    expect(result.current.externalGames.map((g) => g.name)).toEqual(['Star Valor']);
    expect(result.current.library.map((g) => g.name)).toEqual(['Soulmask', 'Steam Dos']);
    expect(result.current.fuentes.falloIpc).toBe(true);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_IPC);
  });

  it('no emite avisos propios: ni por aplicar ni por fallo (garantía del antiguo «el aviso del re-escaneo no menciona desinstalados de Heronite» y «avisa del error…»)', () => {
    const onNotify = vi.fn();
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [], onNotify }));
    act(() => {
      result.current.aplicarInstalado(rCompletaDos);
      result.current.registrarFalloInstalado();
    });
    expect(onNotify).not.toHaveBeenCalled();
  });

  it('una biblioteca vacía completa marca vacío confirmado y aviso nulo, sin aviso de escaneo (garantía del antiguo «avisa cuando el re-escaneo no encuentra juegos»)', () => {
    const onNotify = vi.fn();
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [], onNotify }));
    act(() => {
      result.current.aplicarInstalado(respuesta({}));
    });
    expect(result.current.library).toEqual([]);
    expect(result.current.externalGames).toEqual([]);
    expect(result.current.derivado.vacioConfirmado).toBe(true);
    expect(result.current.derivado.avisoDeCobertura).toBeNull();
    expect(onNotify).not.toHaveBeenCalled();
  });

  it('un rechazo del IPC deja un aviso persistente coherente y no hay bandera de actividad en el hook (garantía del antiguo «avisa del error del re-escaneo y restaura scanningLaunchers»)', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    expect('scanningLaunchers' in result.current).toBe(false);
    expect('loadInitial' in result.current).toBe(false);
    expect('rescanExternal' in result.current).toBe(false);
    act(() => {
      result.current.registrarFalloInstalado();
    });
    expect(result.current.fuentes.falloIpc).toBe(true);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_IPC);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
  });
});


// ==================== [INC-06.B.2.2-r1] Fallo de procesamiento, preparación y publicación atómica ====================

describe('[INC-06.B.2.2-r1 · B53/B60] fallo de procesamiento: estado, aviso y vacío confirmado', () => {
  const completaDos = () =>
    aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
      })
    );

  it('conserva las cuatro listas y la última cobertura, no marca falloIpc y deja el aviso neutral persistente', () => {
    const antes = completaDos();
    const despues = aplicarFalloProcesamiento(antes);
    // Mismas listas (misma referencia) y misma cobertura.
    expect(despues.aceptado).toBe(antes.aceptado);
    expect(despues.ultima).toBe(antes.ultima);
    expect(despues.aceptado.steam.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(despues.aceptado.lutris.map((g) => g.name)).toEqual(['Lutris Uno']);
    // Distinto del rechazo IPC.
    expect(despues.falloIpc).toBe(false);
    expect(despues.falloProcesamiento).toBe(true);
    expect(despues.falloPreparacion).toBe(false);
    const d = derivaDeBiblioteca(despues);
    expect(d.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(translator('es')(AVISO_FALLO_PROCESAMIENTO)).toBe(
      'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.'
    );
    expect(d.avisoDeCobertura).not.toBe(AVISO_FALLO_IPC);
    // La biblioteca visible sigue siendo la última válida.
    expect(d.totalVisible).toBe(3);
    expect(d.vacioConfirmado).toBe(false);
    const r = resumenDeEstado(despues);
    expect(r.falloProcesamiento).toBe(true);
    expect(r.falloIpc).toBe(false);
    expect(r.totalVisible).toBe(3);
  });

  it('revoca el vacío confirmado: una biblioteca confirmada vacía deja de afirmar ausencia', () => {
    const vacia = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa'),
        lutris: fuente('ausente'),
        heroic: fuente('completa'),
        heronite: fuente('ausente'),
      })
    );
    expect(derivaDeBiblioteca(vacia).vacioConfirmado).toBe(true);
    expect(derivaDeBiblioteca(vacia).avisoDeCobertura).toBeNull();
    const fallo = aplicarFalloProcesamiento(vacia);
    const d = derivaDeBiblioteca(fallo);
    expect(d.vacioConfirmado).toBe(false);
    expect(d.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(resumenDeEstado(fallo).vacioConfirmado).toBe(false);
    expect(d.totalVisible).toBe(0);
  });

  it('se retira con una respuesta válida: recuperación parcial mantiene solo el aviso de cobertura limitada; completa lo retira todo', () => {
    const fallo = aplicarFalloProcesamiento(completaDos());
    // Recuperación parcial: se vuelve a aplicar con aplicación normal (directa, no fallo).
    const parcial = aplicarReescaneo(
      fallo,
      respuestaQueConserva({
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris'), externoIpc('l2', 'Lutris Dos', 'lutris')]),
      })
    );
    expect(parcial.falloProcesamiento).toBe(false);
    expect(parcial.falloPreparacion).toBe(false);
    expect(parcial.falloIpc).toBe(false);
    const dp = derivaDeBiblioteca(parcial);
    expect(dp.avisoDeCobertura).toBe(AVISO_COBERTURA_LIMITADA);
    expect(dp.coberturaLimitada).toBe(true);
    expect(dp.externosVisibles.map((g) => g.name)).toEqual(['Lutris Uno', 'Lutris Dos']);
    // Completa: sin aviso.
    const completa = aplicarReescaneo(
      parcial,
      respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) })
    );
    const dc = derivaDeBiblioteca(completa);
    expect(dc.avisoDeCobertura).toBeNull();
    expect(dc.coberturaLimitada).toBe(false);
    expect(dc.vacioConfirmado).toBe(false);
  });
});

describe('[INC-06.B.2.2-r1 · B58-A] fallo de preparación: conserva datos, revoca vacío confirmado y no es fallo IPC', () => {
  it('deja aviso de imposibilidad de completar la actualización, distinto del IPC', () => {
    const antes = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) })
    );
    const despues = aplicarFalloPreparacion(antes);
    expect(despues.aceptado).toBe(antes.aceptado);
    expect(despues.ultima).toBe(antes.ultima);
    expect(despues.falloIpc).toBe(false);
    expect(despues.falloPreparacion).toBe(true);
    expect(despues.falloProcesamiento).toBe(false);
    const d = derivaDeBiblioteca(despues);
    expect(d.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(d.avisoDeCobertura).not.toBe(AVISO_FALLO_IPC);
    expect(d.totalVisible).toBe(1);
    expect(resumenDeEstado(despues)).toMatchObject({ falloPreparacion: true, falloIpc: false, totalVisible: 1 });
  });

  it('sobre una biblioteca confirmada vacía revoca el vacío confirmado', () => {
    const vacia = aplicarReescaneo(estadoInicialDeFuentes(), respuesta({}));
    expect(derivaDeBiblioteca(vacia).vacioConfirmado).toBe(true);
    const d = derivaDeBiblioteca(aplicarFalloPreparacion(vacia));
    expect(d.vacioConfirmado).toBe(false);
    expect(d.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
  });
});

describe('[INC-06.B.2.2-r1 · B54] publicación atómica: una sola derivación por transición', () => {
  const rDos = respuesta({
    steam: fuente('completa', [steamIpc(1, 'Steam Uno'), steamIpc(2, 'Steam Dos')]),
    lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris'), externoIpc('l2', 'Steam Uno', 'lutris')]),
  });

  it('publicarEstado deriva una sola vez (antes: aplicar + useMemo = dos) y calcula derivación y resumen juntos', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const e = aplicarReescaneo(estadoInicialDeFuentes(), rDos);
    // `aplicarReescaneo` no deriva.
    expect(spy).not.toHaveBeenCalled();
    const pub = publicarEstado(e);
    expect(spy).toHaveBeenCalledTimes(1);
    expect(pub.estado).toBe(e);
    expect(pub.derivado.totalVisible).toBe(3);
    expect(pub.derivado.porLauncher).toEqual({ steam: 2, lutris: 1, heroic: 0, heronite: 0 });
    expect(pub.derivado.duplicadosOcultos).toBe(1);
    // El resumen corresponde a esa misma derivación, no a una segunda deduplicación.
    expect(pub.resumen.totalVisible).toBe(3);
    expect(pub.resumen.porLauncher).toBe(pub.derivado.porLauncher);
    expect(pub.resumen.vacioConfirmado).toBe(pub.derivado.vacioConfirmado);
    expect(pub.resumen.falloProcesamiento).toBe(false);
    expect(pub.resumen.falloPreparacion).toBe(false);
  });

  it('aplicarInstalado deriva una sola vez por respuesta válida; el render consume lo publicado sin volver a derivar', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result, rerender } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    // El estado inicial vacío ya deriva una vez al montar (aviso y vacío iniciales).
    const inicial = spy.mock.calls.length;
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    // Una única deduplicación por respuesta válida: antes `useMemo` repetía la derivación
    // en el render con las fuentes nuevas (dos en total).
    expect(spy.mock.calls.length).toBe(inicial + 1);
    const derivadoTrasAplicar = result.current.derivado;
    rerender();
    rerender();
    expect(spy.mock.calls.length).toBe(inicial + 1);
    // El render recibe biblioteca, duplicados y contadores de esa misma derivación.
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(result.current.externalGames.map((g) => g.name)).toEqual(['Lutris Uno']);
    expect(result.current.hiddenDuplicates).toBe(1);
    expect(result.current.derivado).toBe(derivadoTrasAplicar);
    expect(result.current.derivado.totalVisible).toBe(3);
    expect(result.current.derivado.porLauncher).toEqual({ steam: 2, lutris: 1, heroic: 0, heronite: 0 });
  });

  it('un fallo conserva la derivación válida anterior sin volver a derivar (ni una deduplicación más)', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result, rerender } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const llamadas = spy.mock.calls.length;
    const derivadoAntes = result.current.derivado;
    let resumen!: ReturnType<typeof result.current.registrarFalloProcesamiento>;
    act(() => {
      resumen = result.current.registrarFalloProcesamiento();
    });
    rerender();
    // Sin segunda derivación: se reutiliza la derivación válida anterior y solo cambian
    // los metadatos de fallo, aviso y vacío confirmado.
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.duplicadosOcultos).toBe(derivadoAntes.duplicadosOcultos);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.porLauncher).toBe(derivadoAntes.porLauncher);
    expect(result.current.derivado.totalVisible).toBe(derivadoAntes.totalVisible);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
    expect(resumen.falloProcesamiento).toBe(true);
    expect(resumen.totalVisible).toBe(3);
    expect(result.current.fuentes.falloProcesamiento).toBe(true);
    expect(result.current.fuentes.aceptado.steam.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
  });

  it('un fallo de IPC conserva la derivación válida anterior sin volver a derivar', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const llamadas = spy.mock.calls.length;
    const derivadoAntes = result.current.derivado;
    act(() => {
      result.current.registrarFalloInstalado();
    });
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_IPC);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.duplicadosOcultos).toBe(derivadoAntes.duplicadosOcultos);
    expect(result.current.fuentes.falloIpc).toBe(true);
  });

  it('[r2 · R1/R3/R4] un fallo de preparación no deriva: reutiliza la derivación válida anterior y solo ajusta aviso y vacío confirmado', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const llamadas = spy.mock.calls.length;
    const derivadoAntes = result.current.derivado;
    const estadoAntes = result.current.fuentes;
    let resumen!: ReturnType<typeof result.current.registrarFalloPreparacion>;
    act(() => {
      resumen = result.current.registrarFalloPreparacion();
    });
    // R1: registrar fallo de preparación no ejecuta `dedupeAgainstSteam`.
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(resumen.falloPreparacion).toBe(true);
    expect(resumen.falloIpc).toBe(false);
    expect(resumen.falloProcesamiento).toBe(false);
    // R3: listas, cobertura, contadores y derivación de datos intactos (mismas referencias).
    expect(result.current.fuentes.aceptado).toBe(estadoAntes.aceptado);
    expect(result.current.fuentes.ultima).toBe(estadoAntes.ultima);
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
    expect(result.current.externalGames).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.externosAceptados).toBe(derivadoAntes.externosAceptados);
    expect(result.current.derivado.porLauncher).toBe(derivadoAntes.porLauncher);
    expect(result.current.derivado.duplicadosOcultos).toBe(derivadoAntes.duplicadosOcultos);
    expect(result.current.derivado.totalVisible).toBe(derivadoAntes.totalVisible);
    expect(result.current.derivado.coberturaLimitada).toBe(derivadoAntes.coberturaLimitada);
    expect(resumen.totalVisible).toBe(3);
    expect(resumen.porLauncher).toBe(derivadoAntes.porLauncher);
    expect(result.current.fuentes.falloPreparacion).toBe(true);
    // R4: aviso persistente existente y vacío confirmado revocado.
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
    expect(resumen.vacioConfirmado).toBe(false);
  });

  it('[r2 · R2] con una publicación válida anterior, si `dedupeAgainstSteam` lanzara al invocarse, el fallo de preparación se completa sin invocarlo', () => {
    // 1) Biblioteca confirmada vacía (para poder probar R4: revoca el vacío confirmado).
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(respuesta({}));
    });
    expect(result.current.derivado.vacioConfirmado).toBe(true);
    expect(result.current.derivado.avisoDeCobertura).toBeNull();
    // 2) Derivación válida con datos.
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const derivadoAntes = result.current.derivado;
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam').mockImplementation(() => {
      throw new Error('dedupeAgainstSteam no debe invocarse');
    });
    try {
      let resumen!: ReturnType<typeof result.current.registrarFalloPreparacion>;
      act(() => {
        resumen = result.current.registrarFalloPreparacion();
      });
      expect(spy).not.toHaveBeenCalled();
      expect(resumen.falloPreparacion).toBe(true);
      expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
      expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    } finally {
      spy.mockRestore();
    }
  });

  it('[r2 · R4] un fallo de preparación sobre una biblioteca confirmada vacía revoca el vacío confirmado y deja el aviso persistente', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(respuesta({}));
    });
    expect(result.current.derivado.vacioConfirmado).toBe(true);
    expect(result.current.fuentes.ultima).toEqual(TODAS_COMPLETAS);
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const llamadas = spy.mock.calls.length;
    let resumen!: ReturnType<typeof result.current.registrarFalloPreparacion>;
    act(() => {
      resumen = result.current.registrarFalloPreparacion();
    });
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
    expect(resumen.vacioConfirmado).toBe(false);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(result.current.fuentes.ultima).toEqual(TODAS_COMPLETAS);
    expect(result.current.library).toEqual([]);
  });

  it('[r2 · R5] tras fallo de preparación, una respuesta válida posterior recupera el estado y deriva exactamente una vez', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
      result.current.registrarFalloPreparacion();
    });
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    const antes = spy.mock.calls.length;
    let resumen!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      resumen = result.current.aplicarInstalado(
        respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]), lutris: fuente('completa', []) })
      );
    });
    expect(spy.mock.calls.length).toBe(antes + 1);
    expect(result.current.fuentes.falloPreparacion).toBe(false);
    expect(result.current.derivado.avisoDeCobertura).toBeNull();
    expect(result.current.derivado.totalVisible).toBe(1);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
    expect(resumen.totalVisible).toBe(1);
    expect(resumen.falloPreparacion).toBe(false);
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno']);
  });

  it('[r2 · R6] dos transiciones consecutivas dentro del mismo act mantienen coherentes estado, derivación y resumen sin render intermedio', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    const derivadoInicial = result.current.derivado;
    let resumenPreparacion!: ReturnType<typeof result.current.registrarFalloPreparacion>;
    let resumenAplicado!: ReturnType<typeof result.current.aplicarInstalado>;
    act(() => {
      result.current.aplicarInstalado(rDos);
      // Dentro del mismo act, sin render intermedio: la siguiente transición parte de la
      // publicación vigente en la ref (rDos), no de un render anterior.
      resumenPreparacion = result.current.registrarFalloPreparacion();
      // Y la siguiente respuesta válida parte del estado con fallo de preparación.
      resumenAplicado = result.current.aplicarInstalado(
        respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) })
      );
    });
    expect(derivadoInicial.totalVisible).toBe(0);
    expect(resumenPreparacion.totalVisible).toBe(3);
    expect(resumenPreparacion.falloPreparacion).toBe(true);
    expect(resumenPreparacion.vacioConfirmado).toBe(false);
    expect(resumenAplicado.totalVisible).toBe(1);
    expect(resumenAplicado.falloPreparacion).toBe(false);
    expect(resumenAplicado.vacioConfirmado).toBe(false);
    expect(result.current.fuentes.falloPreparacion).toBe(false);
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno']);
    expect(result.current.derivado.totalVisible).toBe(1);
    expect(result.current.derivado.porLauncher).toEqual(resumenAplicado.porLauncher);
  });

  it('[r2 · R6] dos fallos consecutivos dentro del mismo act conservan la derivación y el estado vigentes', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const derivadoAntes = result.current.derivado;
    const llamadas = spy.mock.calls.length;
    act(() => {
      result.current.registrarFalloPreparacion();
      result.current.registrarFalloInstalado();
    });
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_IPC);
    expect(result.current.fuentes.falloIpc).toBe(true);
    expect(result.current.fuentes.falloPreparacion).toBe(false);
    expect(result.current.derivado.totalVisible).toBe(3);
  });

  it('[r2 · R7] una excepción durante la derivación de una respuesta válida no modifica la publicación vigente (ni lista, ni derivación, ni ref)', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const fuentesAntes = result.current.fuentes;
    const derivadoAntes = result.current.derivado;
    const countsAntes = result.current.counts;
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam').mockImplementationOnce(() => {
      throw new Error('derivación rota');
    });
    try {
      let lanzo: unknown;
      act(() => {
        try {
          result.current.aplicarInstalado(
            respuesta({ steam: fuente('completa', [steamIpc(9, 'Steam Nueve')]) })
          );
        } catch (e) {
          lanzo = e;
        }
      });
      expect(lanzo).toBeInstanceOf(Error);
      expect((lanzo as Error).message).toBe('derivación rota');
      expect(result.current.fuentes).toBe(fuentesAntes);
      expect(result.current.derivado).toBe(derivadoAntes);
      expect(result.current.counts).toBe(countsAntes);
      expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
      expect(result.current.fuentes.falloProcesamiento).toBe(false);
      expect(result.current.fuentes.falloPreparacion).toBe(false);
      expect(result.current.fuentes.falloIpc).toBe(false);
    } finally {
      spy.mockRestore();
    }
    // La ref tampoco avanzó: una respuesta válida posterior se aplica sobre rDos.
    act(() => {
      result.current.aplicarInstalado(respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) }));
    });
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno']);
    expect(result.current.derivado.totalVisible).toBe(1);
  });

  it('[r2 · R8] los fallos de IPC y de procesamiento conservan sus garantías (sin re-derivar, estado y aviso propios)', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
    });
    const derivadoAntes = result.current.derivado;
    const llamadas = spy.mock.calls.length;
    let rIpc!: ReturnType<typeof result.current.registrarFalloInstalado>;
    act(() => {
      rIpc = result.current.registrarFalloInstalado();
    });
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(rIpc.falloIpc).toBe(true);
    expect(rIpc.falloProcesamiento).toBe(false);
    expect(rIpc.falloPreparacion).toBe(false);
    expect(result.current.fuentes.falloIpc).toBe(true);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_IPC);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
    let rProc!: ReturnType<typeof result.current.registrarFalloProcesamiento>;
    act(() => {
      rProc = result.current.registrarFalloProcesamiento();
    });
    expect(spy.mock.calls.length).toBe(llamadas);
    expect(rProc.falloProcesamiento).toBe(true);
    expect(rProc.falloIpc).toBe(false);
    expect(rProc.falloPreparacion).toBe(false);
    expect(result.current.fuentes.falloProcesamiento).toBe(true);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_PROCESAMIENTO);
    expect(result.current.derivado.externosVisibles).toBe(derivadoAntes.externosVisibles);
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno', 'Steam Dos']);
  });

  it('tras recuperación, la respuesta válida deriva de nuevo y los avisos se retiran (parcial conserva el de cobertura)', () => {
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(rDos);
      result.current.registrarFalloProcesamiento();
    });
    const antes = spy.mock.calls.length;
    act(() => {
      result.current.aplicarInstalado(respuestaQueConserva({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) }));
    });
    expect(spy.mock.calls.length).toBe(antes + 1);
    expect(result.current.fuentes.falloProcesamiento).toBe(false);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_COBERTURA_LIMITADA);
    act(() => {
      result.current.aplicarInstalado(respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) }));
    });
    expect(result.current.derivado.avisoDeCobertura).toBeNull();
    expect(result.current.derivado.coberturaLimitada).toBe(false);
  });
});

describe('[INC-06.B.2.2-r1 · B58-B/C] rechazo de IPC frente a respuesta válida truncada en un manual', () => {
  it('rechazo del IPC: falloIpc (aviso de IPC), no fallo de procesamiento, conserva el último estado y su derivación', () => {
    const { result } = renderHook(() => useLibrary({ getHwTags: () => [] }));
    act(() => {
      result.current.aplicarInstalado(
        respuesta({ steam: fuente('completa', [steamIpc(1, 'Steam Uno')]) })
      );
    });
    const derivadoAntes = result.current.derivado;
    const spy = vi.spyOn(dedupe, 'dedupeAgainstSteam');
    act(() => {
      result.current.registrarFalloInstalado();
    });
    expect(result.current.library.map((g) => g.name)).toEqual(['Steam Uno']);
    expect(result.current.derivado.externosVisibles).toEqual(derivadoAntes.externosVisibles);
    expect(result.current.derivado.avisoDeCobertura).toBe(AVISO_FALLO_IPC);
    expect(result.current.derivado.vacioConfirmado).toBe(false);
    // Sin re-derivar lo que acaba de fallar (reutiliza la derivación anterior).
    expect(spy).not.toHaveBeenCalled();
  });

  it('respuesta válida pero incompleta (falta `steam`): el mensaje neutro no afirma éxito ni habla de IPC', () => {
    expect(translator('es')(AVISO_FALLO_PROCESAMIENTO)).toBe(
      'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.'
    );
    expect(AVISO_FALLO_PROCESAMIENTO).not.toBe(AVISO_FALLO_IPC);
    expect(translator('es')(AVISO_FALLO_PROCESAMIENTO)).not.toMatch(/fallo de IPC|No se pudo actualizar/);
  });
});


// ==================== [PUB-STEAM.2.A] Cobertura `deshabilitado` ====================
//
// [PUB-STEAM.2.A.1] Adaptación justificada: la prueba original
// «no sustituye la lista aceptada: conserva los juegos externos ya aceptados» afirmaba que
// una fuente `deshabilitado` **conservaba** sus juegos en el inventario activo. Eso era el
// defecto que corrige la auditoría externa: una fuente que no se consultó no puede seguir
// aportando juegos al inventario **activo**. Ahora `deshabilitado` retira sus juegos (los
// sustituye por vacío), sin afirmar ausencia (`ausente`) ni tocar datos históricos.

describe('[PUB-STEAM.2.A.1] una fuente deshabilitada retira sus juegos del inventario activo', () => {
  it('fuente activa→deshabilitado: cero juegos externos visibles y contadores coherentes', () => {
    const conLutris = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heroic: fuente('completa', [externoIpc('h1', 'Heroic Uno', 'heroic')]),
      })
    );
    expect(derivaDeBiblioteca(conLutris).externosVisibles.map((g) => g.name)).toEqual([
      'Lutris Uno',
      'Heroic Uno',
    ]);

    const conDeshabilitado = aplicarReescaneo(
      conLutris,
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    // Una fuente no consultada no aporta juegos al inventario activo.
    expect(conDeshabilitado.aceptado.lutris).toEqual([]);
    expect(conDeshabilitado.aceptado.heroic).toEqual([]);
    const d = derivaDeBiblioteca(conDeshabilitado);
    expect(d.externosVisibles).toHaveLength(0);
    expect(d.externosAceptados).toHaveLength(0);
    expect(d.porLauncher).toEqual({ steam: 1, lutris: 0, heroic: 0, heronite: 0 });
    expect(d.totalVisible).toBe(1);
    expect(d.duplicadosOcultos).toBe(0);
  });

  it('reactivación individual: un lanzador vuelve a aportar juegos con una lectura válida', () => {
    const deshabilitado = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    expect(derivaDeBiblioteca(deshabilitado).externosVisibles).toHaveLength(0);

    const reactivado = aplicarReescaneo(
      deshabilitado,
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(reactivado);
    expect(d.externosVisibles.map((g) => g.name)).toEqual(['Lutris Uno']);
    expect(d.porLauncher.lutris).toBe(1);
    expect(d.porLauncher.heroic).toBe(0);
    expect(d.totalVisible).toBe(1);
  });

  it('un fallo IPC conserva el último inventario válido aunque hubiera deshabilitadas', () => {
    const conExterno = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const trasFallo = aplicarFalloIpc(conExterno);
    expect(trasFallo.aceptado).toEqual(conExterno.aceptado);
    expect(trasFallo.falloIpc).toBe(true);
    expect(derivaDeBiblioteca(trasFallo).externosVisibles).toHaveLength(0);
    expect(derivaDeBiblioteca(trasFallo).totalVisible).toBe(1);
  });

  it('`parcial` y `no_disponible` siguen conservando la lista aceptada anterior', () => {
    const base = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
      })
    );
    const parcial = aplicarReescaneo(
      base,
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('parcial', [externoIpc('l2', 'Lutris Dos', 'lutris')], 'ilegible'),
        heroic: fuente('no_disponible', [], 'sin permiso'),
      })
    );
    expect(parcial.aceptado.lutris.map((g) => g.name)).toEqual(['Lutris Uno']);
    expect(derivaDeBiblioteca(parcial).coberturaLimitada).toBe(true);
    expect(derivaDeBiblioteca(parcial).avisoDeCobertura).toBe(AVISO_COBERTURA_LIMITADA);
  });

  it('no borra datos históricos: el estado frontend solo contiene inventario activo', () => {
    // El inventario activo de `EstadoDeFuentes` solo guarda listas de juegos de biblioteca;
    // perfiles, benchmarks, comparaciones y sesiones viven en Rust y no se tocan aquí.
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    expect(Object.keys(e)).toEqual(
      expect.arrayContaining(['aceptado', 'ultima', 'falloIpc', 'falloProcesamiento', 'falloPreparacion'])
    );
    expect(Object.keys(e.aceptado).sort()).toEqual(['heroic', 'heronite', 'lutris', 'steam']);
  });

  it('no es cobertura limitada ni produce aviso permanente', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.coberturaLimitada).toBe(false);
    expect(d.avisoDeCobertura).toBeNull();
    expect(d.totalVisible).toBe(1);
  });

  it('[PUB-STEAM.2.C] el vacío confirmado ahora es de la biblioteca soportada: con las externas deshabilitadas y Steam completo y vacío, sí se confirma', () => {
    // [PUB-STEAM.2.C] Aserción cambiada por el nuevo significado aprobado de
    // `vacioConfirmado`: antes esta prueba afirmaba `false` porque «con una fuente
    // deshabilitada no se afirma biblioteca vacía». Ahora el vacío confirmado es el de la
    // biblioteca **soportada**: las fuentes `deshabilitado` quedan fuera de la
    // comprobación (no se convierten en ausentes ni completas), y con Steam (única fuente
    // soportada) completa y vacía el vacío sí se confirma. El aviso sigue siendo nulo.
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.totalVisible).toBe(0);
    expect(d.vacioConfirmado).toBe(true);
    expect(d.avisoDeCobertura).toBeNull();
    // Las deshabilitadas no se cuentan como soportadas.
    expect(d.fuentesSoportadas).toEqual(['steam']);
  });

  it('sin fuentes deshabilitadas el vacío confirmado sigue funcionando (Steam completo y vacío)', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('ausente'),
        heroic: fuente('ausente'),
        heronite: fuente('ausente'),
      })
    );
    expect(derivaDeBiblioteca(e).vacioConfirmado).toBe(true);
  });
});

// ==================== [PUB-STEAM.2.C] Vacío confirmado de la biblioteca soportada ====================
//
// El nuevo significado de `vacioConfirmado` exige a la vez: respuesta válida, al menos una
// fuente soportada, todas las soportadas en `completa` o `ausente`, total visible cero y
// ningún fallo IPC, de procesamiento ni de preparación. Las fuentes `deshabilitado` quedan
// fuera de la comprobación (no se convierten en ausentes ni completas).

describe('[PUB-STEAM.2.C] vacioConfirmado = vacío confirmado de la biblioteca soportada', () => {
  it('1. Steam completo y vacío, externas deshabilitadas: vacío confirmado', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.totalVisible).toBe(0);
    expect(d.vacioConfirmado).toBe(true);
    expect(d.coberturaLimitada).toBe(false);
    expect(d.avisoDeCobertura).toBeNull();
    expect(d.fuentesSoportadas).toEqual(['steam']);
  });

  it('2. Steam ausente, externas deshabilitadas: vacío confirmado', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('ausente'),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.totalVisible).toBe(0);
    expect(d.vacioConfirmado).toBe(true);
    expect(d.fuentesSoportadas).toEqual(['steam']);
  });

  it('3. Steam parcial o no disponible: vacío NO confirmado', () => {
    for (const cobertura of ['parcial', 'no_disponible'] as const) {
      const e = aplicarReescaneo(
        estadoInicialDeFuentes(),
        respuesta({
          steam: fuente(cobertura, [], 'x'),
          lutris: fuente('deshabilitado'),
          heroic: fuente('deshabilitado'),
          heronite: fuente('deshabilitado'),
        })
      );
      const d = derivaDeBiblioteca(e);
      expect(d.totalVisible).toBe(0);
      expect(d.vacioConfirmado).toBe(false);
    }
  });

  it('4. sin respuesta válida: vacío NO confirmado y soporte aún desconocido', () => {
    const d = derivaDeBiblioteca(estadoInicialDeFuentes());
    expect(d.vacioConfirmado).toBe(false);
    expect(d.fuentesSoportadas).toEqual([]);
  });

  it('5. todas las fuentes deshabilitadas: vacío NO confirmado', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('deshabilitado'),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.totalVisible).toBe(0);
    expect(d.vacioConfirmado).toBe(false);
    // Ninguna fuente soportada, pero la respuesta válida existe: el aviso no es de cobertura.
    expect(d.fuentesSoportadas).toEqual([]);
    expect(d.coberturaLimitada).toBe(false);
  });

  it('6. fallos IPC, procesamiento y preparación posteriores revocan el vacío y conservan los datos anteriores', () => {
    const vacia = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    expect(derivaDeBiblioteca(vacia).vacioConfirmado).toBe(true);

    for (const fallo of [aplicarFalloIpc, aplicarFalloProcesamiento, aplicarFalloPreparacion]) {
      const tras = fallo(vacia);
      // Datos y cobertura anteriores intactos.
      expect(tras.aceptado).toBe(vacia.aceptado);
      expect(tras.ultima).toBe(vacia.ultima);
      const d = derivaDeBiblioteca(tras);
      expect(d.vacioConfirmado).toBe(false);
      expect(d.totalVisible).toBe(0);
    }
  });

  it('7. Steam con juegos: vacío NO confirmado', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('deshabilitado'),
        heroic: fuente('deshabilitado'),
        heronite: fuente('deshabilitado'),
      })
    );
    const d = derivaDeBiblioteca(e);
    expect(d.totalVisible).toBe(1);
    expect(d.vacioConfirmado).toBe(false);
  });
});

// ==================== [PUB-STEAM.2.C] Fuentes soportadas para los filtros de plataforma ====================

describe('[PUB-STEAM.2.C] fuentesSoportadas derivadas de la última respuesta válida', () => {
  it('una fuente deshabilitado no está soportada; los demás estados sí', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', []),
        lutris: fuente('parcial', [], 'x'),
        heroic: fuente('no_disponible', [], 'y'),
        heronite: fuente('deshabilitado'),
      })
    );
    expect(derivaDeBiblioteca(e).fuentesSoportadas).toEqual(['steam', 'lutris', 'heroic']);
  });

  it('sin respuesta válida no se conoce el soporte: lista vacía', () => {
    expect(derivaDeBiblioteca(estadoInicialDeFuentes()).fuentesSoportadas).toEqual([]);
  });

  it('una fuente soportada con cero juegos conserva su lugar en la lista', () => {
    const e = aplicarReescaneo(
      estadoInicialDeFuentes(),
      respuesta({
        steam: fuente('completa', [steamIpc(1, 'Steam Uno')]),
        lutris: fuente('completa', []),
        heroic: fuente('ausente'),
        heronite: fuente('deshabilitado'),
      })
    );
    expect(derivaDeBiblioteca(e).fuentesSoportadas).toEqual(['steam', 'lutris', 'heroic']);
  });
});
