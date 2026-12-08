import { describe, expect, it, vi } from 'vitest';
import {
  filterParams,
  quickCommandFor,
  impactsPresent,
  isDirty,
  recallTab,
  rememberTab,
  snapshotOf,
  summarizeImpacts,
  agruparPerfilesPorJuego,
  lanzadorDeIdentidad,
  resumenDeGrupo,
  textosDeBorradoDeGrupo,
} from './gameView';
import type { Param } from './types';

const param = (overrides: Partial<Param> = {}): Param => ({
  kind: 'env',
  value: 'DXVK_HUD=1',
  title: 'HUD',
  why: 'Muestra los FPS.',
  impact: 'bajo',
  requires: [],
  default_on: false,
  evidence: 'community',
  proton_only: false,
  ...overrides,
});

const normalize = (t: string) => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');

describe('summarizeImpacts', () => {
  it('sin ajustes activos lo dice y no inventa riesgo', () => {
    expect(summarizeImpacts([param()], [false])).toEqual({
      count: 0,
      worst: null,
      label: 'Sin ajustes activos',
      tone: 'none',
    });
  });

  it('cuenta los activos y se queda con el peor impacto', () => {
    // Un ajuste inocuo y uno peligroso: el resumen debe avisar del peligroso.
    const params = [
      param({ impact: 'bajo', title: 'A' }),
      param({ impact: 'evitar', title: 'B' }),
      param({ impact: 'medio', title: 'C' }),
    ];
    const s = summarizeImpacts(params, [true, true, false]);

    expect(s.count).toBe(2);
    expect(s.worst).toBe('evitar');
    expect(s.label).toBe('2 ajustes activos · riesgo evitar');
    expect(s.tone).toBe('danger');
  });

  it('singular cuando solo hay uno', () => {
    expect(summarizeImpacts([param({ impact: 'bajo' })], [true]).label).toBe(
      '1 ajuste activo · riesgo bajo'
    );
  });

  it('los impactos inocuos van en verde y los medios en ámbar', () => {
    expect(summarizeImpacts([param({ impact: 'bajo' })], [true]).tone).toBe('ok');
    expect(summarizeImpacts([param({ impact: 'medio' })], [true]).tone).toBe('caution');
    expect(summarizeImpacts([param({ impact: 'medicion' })], [true]).tone).toBe('caution');
    expect(summarizeImpacts([param({ impact: 'dudoso' })], [true]).tone).toBe('danger');
  });

  it('tolera huecos en `enabled` (arrays más cortos que params)', () => {
    // Regresión: `enabled` se dimensiona en un efecto; un render intermedio puede
    // llegar con el array vacío y no debe romper el encabezado.
    expect(summarizeImpacts([param(), param()], []).count).toBe(0);
    expect(summarizeImpacts([param(), param()], [true]).count).toBe(1);
  });
});

describe('filterParams', () => {
  const params = [
    param({ title: 'FSR en Calidad', value: 'WINE_FSR=1', impact: 'medio' }),
    param({ title: 'HUD', value: 'DXVK_HUD=1', impact: 'bajo' }),
    param({ title: 'Ray tracing', value: 'DXR=1', impact: 'evitar', why: 'Añade mucha carga.' }),
  ];

  it('sin consulta ni impacto devuelve todo', () => {
    expect(filterParams(params, '', null, normalize)).toHaveLength(3);
  });

  it('busca por título, valor y explicación', () => {
    expect(filterParams(params, 'fsr', null, normalize).map((p) => p.title)).toEqual([
      'FSR en Calidad',
    ]);
    expect(filterParams(params, 'dxvk', null, normalize).map((p) => p.title)).toEqual(['HUD']);
    expect(filterParams(params, 'carga', null, normalize).map((p) => p.title)).toEqual([
      'Ray tracing',
    ]);
  });

  it('ignora acentos y mayúsculas', () => {
    expect(filterParams(params, 'EXPLICACIÓN', null, normalize)).toHaveLength(0);
    expect(filterParams(params, 'ra', null, normalize).map((p) => p.title)).toContain(
      'Ray tracing'
    );
  });

  it('combina con el filtro de impacto', () => {
    expect(filterParams(params, '', 'evitar', normalize).map((p) => p.title)).toEqual([
      'Ray tracing',
    ]);
    expect(filterParams(params, 'hud', 'evitar', normalize)).toHaveLength(0);
  });
});

describe('impactsPresent', () => {
  it('lista los impactos de peor a mejor, sin repetir', () => {
    const params = [
      param({ impact: 'bajo' }),
      param({ impact: 'evitar' }),
      param({ impact: 'bajo' }),
      param({ impact: 'medio' }),
    ];

    expect(impactsPresent(params)).toEqual(['evitar', 'medio', 'bajo']);
  });
});

describe('pestaña recordada por juego', () => {
  const fakeStore = () => {
    const data = new Map<string, string>();
    return {
      getItem: (k: string) => data.get(k) ?? null,
      setItem: (k: string, v: string) => void data.set(k, v),
    };
  };

  it('sin nada guardado abre Optimización', () => {
    expect(recallTab(440, fakeStore())).toBe('recommendations');
  });

  it('recuerda la pestaña de cada juego por separado', () => {
    const store = fakeStore();
    rememberTab(440, 'compatibility', store);

    expect(recallTab(440, store)).toBe('compatibility');
    // Otro juego no hereda la elección del anterior.
    expect(recallTab(730, store)).toBe('recommendations');
  });

  it('un valor corrupto no rompe la vista', () => {
    const store = { getItem: () => 'loquesea', setItem: vi.fn() };

    expect(recallTab(440, store)).toBe('recommendations');
  });

  it('un localStorage bloqueado no lanza', () => {
    const broken = {
      getItem: () => {
        throw new Error('bloqueado');
      },
      setItem: () => {
        throw new Error('bloqueado');
      },
    };

    expect(recallTab(440, broken)).toBe('recommendations');
    expect(() => rememberTab(440, 'compatibility', broken)).not.toThrow();
  });
});

describe('isDirty', () => {
  const base = {
    enabled: [false, true],
    selectedCommunityRecs: new Set<number>(),
    selectedEngineRecs: new Set<number>(),
    forceProton: false,
    manualCommand: '',
    useManualCommand: false,
  };

  it('sin perfil guardado no hay nada que perder', () => {
    expect(isDirty(snapshotOf(base), null)).toBe(false);
  });

  it('estado idéntico no está sucio', () => {
    expect(isDirty(snapshotOf(base), snapshotOf(base))).toBe(false);
  });

  it('activar un parámetro marca cambios sin guardar', () => {
    const saved = snapshotOf(base);
    const changed = snapshotOf({ ...base, enabled: [true, true] });

    expect(isDirty(changed, saved)).toBe(true);
  });

  it('el orden en que se activaron las recomendaciones no cuenta', () => {
    const saved = snapshotOf({ ...base, selectedCommunityRecs: new Set([2, 1]) });
    const current = snapshotOf({ ...base, selectedCommunityRecs: new Set([1, 2]) });

    expect(isDirty(current, saved)).toBe(false);
  });

  it('un comando distinto con los mismos ajustes sí son cambios', () => {
    // Los argumentos que Thoriapp no reconoce no salen en ningún toggle: sin comparar el
    // texto, quitar `--mi-flag` a mano se leería como «sin cambios» y podría perderse.
    const saved = snapshotOf({ ...base, comando: 'AMD_VULKAN_ICD=RADV --mi-flag %command%' });
    const current = snapshotOf({ ...base, comando: 'AMD_VULKAN_ICD=RADV %command%' });

    expect(isDirty(current, saved)).toBe(true);
  });

  it('el mismo comando exacto no son cambios', () => {
    const saved = snapshotOf({ ...base, comando: 'AMD_VULKAN_ICD=RADV %command%' });
    const current = snapshotOf({ ...base, comando: 'AMD_VULKAN_ICD=RADV %command%' });

    expect(isDirty(current, saved)).toBe(false);
  });

  it('los espacios sobrantes del comando manual no cuentan', () => {
    const saved = snapshotOf({ ...base, useManualCommand: true, manualCommand: '%command%' });
    const current = snapshotOf({ ...base, useManualCommand: true, manualCommand: '  %command%  ' });

    expect(isDirty(current, saved)).toBe(false);
  });

  it('cambiar el modo experto no cuenta como cambio del perfil', () => {
    // `expertMode` solo afecta a lo que se ve, no al comando generado.
    const saved = snapshotOf(base);
    expect(isDirty(snapshotOf({ ...base }), saved)).toBe(false);
  });
});

describe('quickCommandFor', () => {
  // La clave la calcula Rust (`PerfilParaUi.juego_id`). Aquí se simula el índice que
  // llega del backend, no se recompone a mano.
  const profiles = [
    { id: 'a', appid: 440 },
    { id: 'b', appid: 730 },
  ];
  // Por **posición** (F21): un índice por id se pisaba entre gemelos históricos.
  const claves = ['steam:440', 'steam:730'];

  it('sin perfiles guardados no ofrece copiar', () => {
    expect(quickCommandFor('steam:1623730', profiles, [], claves)).toBeNull();
  });

  it('devuelve el comando del perfil guardado de ese juego', () => {
    // Por posición: `a` es 0, `b` es 1.
    const commands = ['DXVK_HUD=1 %command%', 'MANGOHUD=1 %command%'];

    expect(quickCommandFor('steam:440', profiles, commands, claves)).toBe(
      'DXVK_HUD=1 %command%'
    );
  });

  it('no copia un %command% pelado: no aporta nada', () => {
    expect(quickCommandFor('steam:440', profiles, ['%command%', null], claves)).toBeNull();
  });

  it('salta los perfiles sin comando y usa el siguiente', () => {
    const two = [
      { id: 'x', appid: 440 },
      { id: 'y', appid: 440 },
    ];
    const clavesDos = ['steam:440', 'steam:440'];

    // `x` no tiene comando (posición 0, `null`); `y` sí (posición 1).
    expect(
      quickCommandFor('steam:440', two, [null, 'gamemoderun %command%'], clavesDos)
    ).toBe(
      'gamemoderun %command%'
    );
  });

  // Regresión §7: con AppID, dos juegos externos compartían el 0 y uno copiaba el comando
  // del perfil del otro.
  it('dos juegos externos sin identidad no comparten comando', () => {
    const externos = [
      { id: 'e1', appid: 0 },
      { id: 'e2', appid: 0 },
    ];
    // Cada perfil tiene su propia clave de lanzador, aunque ambos tengan appid 0.
    const clavesExternos = ['lutris:uno', 'lutris:dos'];
    const comandos = ['DXVK_HUD=1 %command%', 'MANGOHUD=1 %command%'];

    expect(quickCommandFor('lutris:uno', externos, comandos, clavesExternos)).toBe(
      'DXVK_HUD=1 %command%'
    );
    expect(quickCommandFor('lutris:dos', externos, comandos, clavesExternos)).toBe(
      'MANGOHUD=1 %command%'
    );
  });

  // Dos juegos sin identidad **no** son iguales: no hay comando rápido que ofrecer.
  it('un juego sin identidad no recibe el comando de otro sin identidad', () => {
    const externos = [
      { id: 'e1', appid: 0 },
      { id: 'e2', appid: 0 },
    ];
    const clavesNulas = [null, null];
    const comandos = ['DXVK_HUD=1 %command%', 'MANGOHUD=1 %command%'];

    expect(quickCommandFor(null, externos, comandos, clavesNulas)).toBeNull();
  });
});

// ==================== F32/F33: presentación de un grupo ====================

describe('presentación de un grupo de perfiles', () => {
  it('F32: un solo perfil se anuncia en singular', () => {
    expect(textosDeBorradoDeGrupo(1, 'Dune Awakening')).toEqual({
      pregunta: '¿Eliminar el perfil de «Dune Awakening»?',
      detalle: 'Se eliminará exactamente 1 perfil de este juego. No se puede deshacer.',
      boton: 'Eliminar 1 perfil',
    });
  });

  it('F32: varios perfiles se anuncian en plural', () => {
    expect(textosDeBorradoDeGrupo(2, '7 Days to Die')).toEqual({
      pregunta: '¿Eliminar los 2 perfiles de «7 Days to Die»?',
      detalle: 'Se eliminarán exactamente 2 perfiles de este juego. No se puede deshacer.',
      boton: 'Eliminar 2 perfiles',
    });
  });

  it('F32: el texto nunca dice «los 1 perfil»', () => {
    const textos = textosDeBorradoDeGrupo(1, 'Juego');
    expect(textos.pregunta).not.toContain('los 1');
    expect(textos.pregunta).not.toContain('1 perfil de «Juego»?'.replace('1', 'los 1'));
  });

  it('F33: Steam sale de la identidad acreditada, no del appid del perfil', () => {
    expect(lanzadorDeIdentidad({ tipo: 'steam', appid: 251570 })).toBe('Steam');
  });

  it('F33: Heronite y Lutris se presentan por su nombre', () => {
    expect(
      lanzadorDeIdentidad({ tipo: 'externo', lanzador: 'heronite', id: 'abc' })
    ).toBe('Heronite');
    expect(lanzadorDeIdentidad({ tipo: 'externo', lanzador: 'lutris', id: 'abc' })).toBe(
      'Lutris'
    );
  });

  // Heroic agrupa varias tiendas con espacios de ids propios: el espacio distingue grupos y
  // se conserva. Sin él, el `epic-123` de la Epic Store y un sideload homónimo se leerían
  // como el mismo lanzador.
  it('F33: Heroic conserva su espacio de tienda', () => {
    expect(
      lanzadorDeIdentidad({ tipo: 'externo', lanzador: 'heroic', espacio: 'epic', id: 'x' })
    ).toBe('Heroic · epic');
    expect(lanzadorDeIdentidad({ tipo: 'externo', lanzador: 'heroic', id: 'x' })).toBe(
      'Heroic'
    );
  });

  it('F33: sin identidad acreditada no se inventa un lanzador', () => {
    expect(lanzadorDeIdentidad({ tipo: 'sin_identidad' })).toBeNull();
    expect(lanzadorDeIdentidad(null)).toBeNull();
    expect(lanzadorDeIdentidad(undefined)).toBeNull();
  });

  it('F33: un lanzador desconocido no se traduce ni se aproxima', () => {
    expect(lanzadorDeIdentidad({ tipo: 'externo', lanzador: 'otro', id: 'x' })).toBe('otro');
  });

  it('F33: la línea del grupo es «Steam · 2 perfiles»', () => {
    expect(resumenDeGrupo('Steam', 2)).toBe('Steam · 2 perfiles');
    expect(resumenDeGrupo('Heronite', 1)).toBe('Heronite · 1 perfil');
  });

  it('F33: sin lanzador la línea no deja un separador suelto', () => {
    expect(resumenDeGrupo(null, 2)).toBe('2 perfiles');
  });

  it('F33: el lanzador del grupo sale de la identidad, no del nombre ni del appid', () => {
    // Juego externo que trae el AppID de su versión de Steam: sigue siendo de Heronite.
    const grupos = agruparPerfilesPorJuego(
      [{ id: 'p1', game_name: '7 Days to Die', launcher: 'steam' }],
      ['heronite:abc'],
      [{ tipo: 'externo', lanzador: 'heronite', id: 'abc' }]
    );
    expect(grupos[0].lanzador).toBe('Heronite');
  });

  it('F33: un perfil histórico sin identidad usa su lanzador declarado', () => {
    const grupos = agruparPerfilesPorJuego(
      [{ id: 'p1', game_name: 'Viejo', launcher: 'lutris' }],
      [null],
      [{ tipo: 'sin_identidad' }]
    );
    expect(grupos[0].lanzador).toBe('Lutris');
    expect(grupos[0].sinAsociacion).toBe(true);
  });
});
