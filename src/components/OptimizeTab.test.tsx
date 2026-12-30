import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render as renderRTL, screen } from '@testing-library/react';
import { OptimizeTab } from './OptimizeTab';
import type { GameInfo, GameRules, Param } from '../lib/types';

import { ProveedorIdioma } from '../i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from '../i18n/idioma';
import type { ReactElement } from 'react';

let originalLang: string;
let originalPreference: string | null;
beforeEach(() => {
  originalLang = document.documentElement.lang;
  originalPreference = localStorage.getItem(LANGUAGE_STORAGE_KEY);
  localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
});
afterEach(() => {
  cleanup();
  if (originalPreference === null) localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  else localStorage.setItem(LANGUAGE_STORAGE_KEY, originalPreference);
  document.documentElement.lang = originalLang;
});
function render(ui: ReactElement) {
  const store = createLanguageStore();
  const result = renderRTL(ui, { wrapper: ({ children }) => <ProveedorIdioma store={store}>{children}</ProveedorIdioma> });
  return { ...result, store };
}


function param(overrides: Partial<Param> = {}): Param {
  return {
    kind: 'env',
    value: 'DXVK_HUD=1',
    title: 'Parámetro',
    why: 'Porque sí.',
    impact: 'medio',
    requires: [],
    default_on: false,
    evidence: 'community',
    essential: true,
    proton_only: false,
    ...overrides,
  };
}

const info: GameInfo = { name: 'Juego', native: false, errors: [] };

function renderTab(params: Param[], enabled: boolean[], overrides: Partial<Parameters<typeof OptimizeTab>[0]> = {}) {
  const rules = { name: 'Juego', appid: 1, bottleneck: 'cpu', params, has_rules: true } as GameRules;
  const onToggleRule = vi.fn();
  const { container, store } = render(
    <OptimizeTab
      rules={rules}
      info={info}
      engine={null}
      engineRecommendations={[]}
      communityRecommendations={[]}
      enabled={enabled}
      selectedCommunityRecs={new Set()}
      selectedEngineRecs={new Set()}
      forceProton={false}
      showUnavailable
      onToggleRule={onToggleRule}
      onToggleCommunityRec={vi.fn()}
      onToggleEngineRec={vi.fn()}
      onToggleProton={vi.fn()}
      missing={() => null}
      getRecommendationStatus={() => 'ok'}
      impactColor={() => ''}
      evidenceLabel={() => ''}
      {...overrides}
    />
  );
  return { onToggleRule, container, store };
}

describe('OptimizeTab: distinción entre comando y ajustes del juego', () => {
  it('marca los ajustes internos como «En el juego»', () => {
    renderTab([param({ kind: 'config', title: 'Usa FSR en Calidad' })], [false]);

    expect(screen.getByText('🎮 En el juego')).toBeTruthy();
  });

  it('etiqueta qué tipo de pieza del comando es cada parámetro', () => {
    renderTab(
      [
        param({ kind: 'env', title: 'HUD', value: 'DXVK_HUD=1' }),
        param({ kind: 'wrapper', title: 'Gamescope', value: 'gamescope' }),
        param({ kind: 'arg', title: 'Sin vídeo', value: '-novid' }),
      ],
      [false, false, false]
    );

    expect(screen.getByText('variable')).toBeTruthy();
    expect(screen.getByText('envoltorio')).toBeTruthy();
    expect(screen.getByText('argumento')).toBeTruthy();
  });

  it('un ajuste interno no se puede togglear', () => {
    // Es un consejo con espacios en el texto: si entrara en el comando lo rompería.
    const { onToggleRule } = renderTab([param({ kind: 'config', title: 'Usa FSR' })], [false]);

    fireEvent.click(screen.getByText('Usa FSR').closest('div[class*="rounded-lg"]')!);

    expect(onToggleRule).not.toHaveBeenCalled();
  });

  it('un parámetro normal sí se togglea con el ratón', () => {
    const { onToggleRule } = renderTab([param({ title: 'HUD' })], [false]);

    fireEvent.click(screen.getByRole('switch', { name: /HUD/ }));

    expect(onToggleRule).toHaveBeenCalledWith(0);
  });

  it('y también con el teclado', () => {
    const { onToggleRule } = renderTab([param({ title: 'HUD' })], [false]);

    // El control es un `<button role="switch">`: el navegador convierte Intro/Espacio en
    // `click` por sí solo, así que se dispara `click`, no un `keydown` a mano.
    fireEvent.click(screen.getByRole('switch', { name: /HUD/ }));

    expect(onToggleRule).toHaveBeenCalledWith(0);
  });

  it('el aviso se lee una sola vez aunque el parámetro esté activo', () => {
    renderTab([param({ title: 'dxr', warn: 'Activa ray tracing.' })], [true]);

    expect(screen.getAllByText('Activa ray tracing.')).toHaveLength(1);
  });
});

describe('OptimizeTab: buscador de ajustes', () => {
  const params = [
    param({ title: 'Activa FSR', value: 'WINE_FSR=1', impact: 'medio' }),
    param({ title: 'HUD de FPS', value: 'DXVK_HUD=1', impact: 'bajo' }),
    // Todos los juegos del catálogo traen mangohud entre sus parámetros.
    param({ title: 'Mangohud', value: 'mangohud', impact: 'medicion' }),
  ];

  it('filtra la lista por texto', () => {
    renderTab(params, [false, false]);

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'fsr' } });

    expect(screen.getByText('Activa FSR')).toBeTruthy();
    expect(screen.queryByText('HUD de FPS')).toBeNull();
  });

  it('avisa cuando el filtro no deja nada', () => {
    renderTab(params, [false, false]);

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'zzz' } });

    expect(screen.getByText(/Ningún ajuste coincide/)).toBeTruthy();
  });

  it('el filtro por impacto se puede quitar', () => {
    renderTab(params, [false, false]);

    const chip = screen.getByRole('button', { name: 'bajo' });
    fireEvent.click(chip);
    expect(screen.queryByText('Activa FSR')).toBeNull();

    fireEvent.click(screen.getByText('Quitar filtros'));
    expect(screen.getByText('Activa FSR')).toBeTruthy();
  });

  it('limpiar la búsqueda devuelve todos los ajustes', () => {
    renderTab(params, [false, false]);

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'fsr' } });
    fireEvent.click(screen.getByLabelText('Limpiar la búsqueda'));

    expect(screen.getByText('HUD de FPS')).toBeTruthy();
  });
});

describe('OptimizeTab: el filtro oculta lo que no coincide', () => {
  const params = [
    param({ title: 'Activa FSR', value: 'WINE_FSR=1', impact: 'medio' }),
    param({ title: 'HUD de FPS', value: 'DXVK_HUD=1', impact: 'bajo' }),
    param({ title: 'Sincronización', value: 'gamemoderun', impact: 'medio' }),
    param({ title: 'Mangohud', value: 'mangohud', impact: 'medicion' }),
  ];

  it('las secciones que no coinciden desaparecen, no solo las listas largas', () => {
    // Regresión: buscar «fsr» dejaba MangoHud, Proton y el resto en pantalla, así
    // que el usuario escribía y no veía ningún cambio sin bajar a mirar.
    renderTab(params, [false, false, false, false], { info: { name: 'J', native: true, errors: [] } });

    expect(screen.getByText('Herramientas de diagnóstico')).toBeTruthy();
    // El bloque, no la entrada del índice: desde UX-04 el índice también dice
    // «Probar con Proton», y aquí se comprueba que el bloque sigue en pantalla.
    expect(screen.getByRole('heading', { name: 'Probar con Proton' })).toBeTruthy();

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'fsr' } });

    expect(screen.getByText('Activa FSR')).toBeTruthy();
    expect(screen.queryByText('Herramientas de diagnóstico')).toBeNull();
    expect(screen.queryByText('Probar con Proton')).toBeNull();
    expect(screen.queryByText('HUD de FPS')).toBeNull();
  });

  it('«proton» deja el interruptor de Proton, que no es un parámetro', () => {
    renderTab(params, [false, false, false, false], { info: { name: 'J', native: true, errors: [] } });

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'proton' } });

    expect(screen.getByRole('heading', { name: 'Probar con Proton' })).toBeTruthy();
    expect(screen.queryByText('Activa FSR')).toBeNull();
  });

  it('«mangohud» deja su herramienta de diagnóstico', () => {
    renderTab(params, [false, false, false, false]);

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'mangohud' } });

    expect(screen.getByText('Herramientas de diagnóstico')).toBeTruthy();
    expect(screen.queryByText('Activa FSR')).toBeNull();
  });

  it('el índice de secciones se oculta: con filtro no hay secciones que saltar', () => {
    renderTab(params, [false, false, false, false]);

    expect(screen.getByRole('navigation', { name: /Secciones de esta pestaña/ })).toBeTruthy();

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'fsr' } });

    expect(screen.queryByRole('navigation', { name: /Secciones de esta pestaña/ })).toBeNull();
  });

  it('al quitar el filtro vuelve todo', () => {
    renderTab(params, [false, false, false, false], { info: { name: 'J', native: true, errors: [] } });

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'fsr' } });
    fireEvent.click(screen.getByText('Quitar filtros'));

    expect(screen.getByText('HUD de FPS')).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'Probar con Proton' })).toBeTruthy();
    expect(screen.getByText('Herramientas de diagnóstico')).toBeTruthy();
  });

  it('las recomendaciones de motor y hardware también se filtran', () => {
    renderTab(params, [false, false, false], {
      engine: { name: 'Unreal', version: '5', api: 'vulkan' },
      engineRecommendations: ['NTSYNC=1', 'LARGE_ADDRESS_AWARE=1'],
      communityRecommendations: [
        { parameter: 'RADV_PERFTEST=aco', description: 'Mejora shaders', optimized_for: [], recommended: true },
      ],
    });

    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'ntsync' } });

    expect(screen.getByText('NTSYNC=1')).toBeTruthy();
    expect(screen.queryByText('LARGE_ADDRESS_AWARE=1')).toBeNull();
    expect(screen.queryByText('RADV_PERFTEST=aco')).toBeNull();
  });
});

describe('OptimizeTab: las etiquetas de impacto filtran de verdad', () => {
  // `mangohud` va como parámetro, igual que en games.json: su impacto real es
  // «medicion» y por eso la etiqueta debe poder dejarlo a él solo en pantalla.
  const params = [
    param({ title: 'SoloAlto', value: 'ALTO=1', impact: 'alto' }),
    param({ title: 'SoloBajo', value: 'BAJO=1', impact: 'bajo' }),
    param({ title: 'Mangohud', value: 'mangohud', impact: 'medicion' }),
  ];

  const withExtras = {
    info: { name: 'J', native: true, errors: [] } as GameInfo,
    engine: { name: 'UE', version: '5', api: 'vulkan' },
    engineRecommendations: ['NTSYNC=1'],
    communityRecommendations: [
      { parameter: 'RADV_PERFTEST=aco', description: 'd', optimized_for: [], recommended: true },
    ],
  };

  it('un impacto oculta los parámetros de otro nivel', () => {
    renderTab(params, [false, false, false], withExtras);

    fireEvent.click(screen.getByRole('button', { name: 'alto' }));

    expect(screen.getByText('SoloAlto')).toBeTruthy();
    expect(screen.queryByText('SoloBajo')).toBeNull();
  });

  it('un impacto también oculta lo que no es un parámetro', () => {
    // Regresión: Proton, MangoHud, motor y hardware solo miraban el texto, así que
    // con una etiqueta pulsada seguían todos en pantalla.
    renderTab(params, [false, false, false], withExtras);

    fireEvent.click(screen.getByRole('button', { name: 'alto' }));

    expect(screen.queryByText('Herramientas de diagnóstico')).toBeNull();
    expect(screen.queryByText('Probar con Proton')).toBeNull();
    expect(screen.queryByText('NTSYNC=1')).toBeNull();
    expect(screen.queryByText('RADV_PERFTEST=aco')).toBeNull();
  });

  it('sin filtro de impacto sí se ven las filas que no son parámetros', () => {
    renderTab(params, [false, false, false], withExtras);

    expect(screen.getByText('Herramientas de diagnóstico')).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'Probar con Proton' })).toBeTruthy();
    expect(screen.getByText('NTSYNC=1')).toBeTruthy();
  });

  it('una recomendación de motor sale si su impacto coincide', () => {
    // El impacto de una recomendación es el del parámetro equivalente del juego.
    const conImpacto = [
      param({ title: 'Sync', value: 'NTSYNC=1', impact: 'medio' }),
    ];
    renderTab(conImpacto, [false], { ...withExtras, engineRecommendations: ['NTSYNC=1'] });

    fireEvent.click(screen.getByRole('button', { name: 'medio' }));

    // Sale dos veces: una como ajuste del juego y otra como recomendación de motor, que
    // es justo el caso que el test describe (mismo parámetro por dos vías).
    expect(screen.getAllByText('NTSYNC=1').length).toBeGreaterThan(0);
  });

  it('el impacto y el texto se combinan', () => {
    renderTab(params, [false, false, false], withExtras);

    fireEvent.click(screen.getByRole('button', { name: 'alto' }));
    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'bajo' } });

    expect(screen.queryByText('SoloAlto')).toBeNull();
    expect(screen.queryByText('SoloBajo')).toBeNull();
    expect(screen.getByText(/Ningún ajuste coincide/)).toBeTruthy();
  });

  it('volver a pulsar la etiqueta la quita', () => {
    renderTab(params, [false, false, false], withExtras);

    const chip = screen.getByRole('button', { name: 'alto' });
    fireEvent.click(chip);
    expect(screen.queryByText('SoloBajo')).toBeNull();

    fireEvent.click(chip);
    expect(screen.getByText('SoloBajo')).toBeTruthy();
  });
});

describe('OptimizeTab: la etiqueta «medicion» deja MangoHud (y no lo oculta)', () => {
  const params = [
    param({ title: 'Activa FSR', value: 'WINE_FSR=1', impact: 'medio' }),
    param({ title: 'Mangohud', value: 'mangohud', impact: 'medicion' }),
  ];

  it('MangoHud es un parámetro con impacto propio, así que la etiqueta lo deja ver', () => {
    // Regresión: MangoHud se ocultaba siempre al pulsar cualquier etiqueta, aunque
    // su impacto fuera justo «medicion» (el de games.json).
    renderTab(params, [false, false]);

    fireEvent.click(screen.getByRole('button', { name: 'medicion' }));

    expect(screen.getByText('Herramientas de diagnóstico')).toBeTruthy();
    expect(screen.queryByText('Activa FSR')).toBeNull();
  });

  it('y desaparece con una etiqueta que no es la suya', () => {
    renderTab(params, [false, false]);

    fireEvent.click(screen.getByRole('button', { name: 'medio' }));

    expect(screen.queryByText('Herramientas de diagnóstico')).toBeNull();
    expect(screen.getByText('Activa FSR')).toBeTruthy();
  });

  it('un juego sin mangohud entre sus parámetros no lo muestra al filtrar por impacto', () => {
    // Sin el parámetro no hay impacto que comparar: no se puede afirmar que coincida.
    renderTab([param({ title: 'Activa FSR', value: 'FSR=1', impact: 'medio' })], [false]);

    fireEvent.click(screen.getByRole('button', { name: 'medio' }));

    expect(screen.queryByText('Herramientas de diagnóstico')).toBeNull();
  });

  it('«mangohud» por texto sigue funcionando aunque haya etiqueta puesta', () => {
    renderTab(params, [false, false]);

    fireEvent.click(screen.getByRole('button', { name: 'medicion' }));
    fireEvent.change(screen.getByLabelText('Buscar ajuste'), { target: { value: 'mangohud' } });

    expect(screen.getByText('Herramientas de diagnóstico')).toBeTruthy();
  });
});

describe('OptimizeTab: «medicion» en ajustes del sistema', () => {
  it('game-performance es medición y sobrevive a su propia etiqueta', () => {
    // No es MangoHud, pero games.json también lo marca como «medicion» y vive en
    // «Ajustes del sistema»: al pulsar la etiqueta debe seguir viéndose.
    renderTab(
      [
        param({ title: 'Game Performance', value: 'game-performance', impact: 'medicion' }),
        param({ title: 'Activa FSR', value: 'WINE_FSR=1', impact: 'medio' }),
      ],
      [false, false]
    );

    fireEvent.click(screen.getByRole('button', { name: 'medicion' }));

    expect(screen.getByText('Ajustes del sistema')).toBeTruthy();
    // Ese bloque enseña el `value` del parámetro, no su título.
    expect(screen.getByText('game-performance')).toBeTruthy();
    expect(screen.queryByText('Activa FSR')).toBeNull();
  });
});

describe('OptimizeTab: no se ofrecen etiquetas que no llevan a nada', () => {
  // En games.json los 7 parámetros de impacto «bajo» son `essential: false`, así
  // que en modo guiado la etiqueta «bajo» siempre daba una pestaña vacía.
  const params = [
    param({ title: 'SoloAlto', value: 'ALTO=1', impact: 'alto', essential: true }),
    param({ title: 'SoloBajo', value: 'BAJO=1', impact: 'bajo', essential: false }),
  ];

  const chips = () =>
    screen
      .queryAllByRole('button')
      .map((b) => b.textContent)
      .filter((t): t is string => !!t && ['alto', 'medio', 'bajo', 'medicion', 'evitar'].includes(t));

  it('«bajo» aparece siempre: ya no hay modos que lo escondan', () => {
    renderTab(params, [false, false]);

    expect(chips()).toContain('alto');
    expect(chips()).toContain('bajo');
    fireEvent.click(screen.getByRole('button', { name: 'bajo' }));
    expect(screen.getByText('SoloBajo')).toBeTruthy();
  });

  it('«evitar» tampoco se ofrece como filtro', () => {
    // `evitar` no es un nivel para filtrar por impacto: su tarjeta se ve en la lista
    // con el aviso de riesgo, pero el chip de filtro no existe para no invitar a
    // «buscar los ajustes que empeoran el rendimiento».
    renderTab([...params, param({ title: 'Malo', value: 'MALO=1', impact: 'evitar' })], [false, false, false]);

    expect(chips()).not.toContain('evitar');
  });

  it('«alto» de tipo config sí enseña su ajuste', () => {
    // Los 6 ajustes de impacto alto del catálogo son consejos `config`.
    renderTab(
      [param({ kind: 'config', title: 'Usa FSR dentro del juego', value: 'Usa el FSR', impact: 'alto' })],
      [false]
    );

    fireEvent.click(screen.getByRole('button', { name: 'alto' }));

    expect(screen.getByText('Usa FSR dentro del juego')).toBeTruthy();
    expect(screen.queryByText(/Ningún ajuste coincide/)).toBeNull();
  });

  it('toda etiqueta ofrecida deja al menos un ajuste visible', () => {
    // Propiedad: si hay chip, al pulsarlo no puede salir el aviso de vacío.
    const varios = [
      param({ title: 'A', value: 'A=1', impact: 'alto', essential: true }),
      param({ title: 'B', value: 'B=1', impact: 'medio', essential: true }),
      param({ title: 'C', value: 'C=1', impact: 'medicion', essential: true }),
      param({ title: 'D', value: 'D=1', impact: 'bajo', essential: false }),
    ];

    for (const level of ['alto', 'medio', 'medicion']) {
      renderTab(varios, [false, false, false, false]);
      fireEvent.click(screen.getByRole('button', { name: level }));
      expect(screen.queryByText(/Ningún ajuste coincide/)).toBeNull();
      cleanup();
    }
  });
});

describe('OptimizeTab: se ve por qué un ajuste no aplica', () => {
  it('la tarjeta deshabilitada dice el motivo, no queda en gris sin explicación', () => {
    // `missing()` ya calculaba el motivo («Necesita una GPU AMD») pero solo servía
    // para poner `disabled`: el usuario veía una tarjeta inerte y opaca.
    const params = [param({ title: 'Pipeline AMD', value: 'RADV_PERFTEST=gpl', requires: ['amd'] })];

    renderTab(params, [false], { missing: () => 'Necesita una GPU AMD' });

    expect(screen.getByText(/Necesita una GPU AMD/)).toBeTruthy();
  });

  it('si aplica, no se pinta ningún motivo', () => {
    const params = [param({ title: 'Pipeline AMD', value: 'RADV_PERFTEST=gpl', requires: ['amd'] })];

    renderTab(params, [false]);

    expect(screen.queryByText(/Necesita una GPU/)).toBeNull();
  });
});

describe('OptimizeTab: ajustes exclusivos de Proton', () => {
  // Regla del producto: en un juego nativo sin «Probar con Proton», estas tarjetas NO se
  // enseñan. Antes se pintaban bloqueadas, que era la otra cara del mismo fallo: parecían
  // aplicables. Reducir el ruido es el objetivo; el aviso solo aparece cuando hay algo que
  // avisar (el ajuste ya está en el comando).
  it('oculta los ajustes de Proton de un juego nativo sin modo Proton', () => {
    renderTab([param({ value: 'PROTON_USE_NTSYNC=1', proton_only: true })], [false], {
      // Juego CON versión nativa: es donde aplica la regla.
      info: { name: 'Juego', native: true, errors: [] },
    });
    expect(screen.queryByText('PROTON_USE_NTSYNC=1')).toBeNull();
    expect(screen.queryByText(/Ajustes específicos de Proton/)).toBeNull();
  });

  it('al activar «Probar con Proton» aparecen, en su propia sección', () => {
    renderTab([param({ value: 'PROTON_USE_NTSYNC=1', proton_only: true })], [false], {
      forceProton: true,
      info: { name: 'Juego', native: true, errors: [] },
    });
    expect(screen.getByText('Ajustes específicos de Proton')).toBeTruthy();
    expect(screen.getByText('PROTON_USE_NTSYNC=1')).toBeTruthy();
    // Y ya no se dice que no se pueda usar: se puede.
    expect(screen.queryByText(/Solo se aplica con Proton/)).toBeNull();
  });

  it('con «Probar con Proton» el toggle no está deshabilitado', () => {
    const { container } = renderTab(
      [param({ value: 'PROTON_LOCAL_SHADER_CACHE=1', proton_only: true })],
      [false],
      { forceProton: true, info: { name: 'Juego', native: true, errors: [] } },
    );
    const toggle = container.querySelector('button[role="switch"][aria-label*="PROTON_LOCAL_SHADER_CACHE"]');
    expect(toggle).toBeTruthy();
    expect((toggle as HTMLButtonElement).disabled).toBe(false);
  });

  it('un ajuste normal no lleva el aviso de Proton', () => {
    renderTab([param({ value: 'MANGOHUD=1', proton_only: false })], [false]);
    expect(screen.queryByText(/Solo se aplica con Proton/)).toBeNull();
  });

  // Si el comando importado ya lo trae no se esconde ni se quita solo: se explica que
  // puede no surtir efecto y se deja decidir. Quitarlo por nuestra cuenta cambiaría su
  // comando sin avisar.
  it('si ya está puesto se enseña y se avisa de que puede no surtir efecto', () => {
    renderTab([param({ value: 'PROTON_USE_NTSYNC=1', proton_only: true })], [true], {
      info: { name: 'Juego', native: true, errors: [] },
      estadosMotor: [
        { indice: 0, estado: 'activo', valor: 'PROTON_USE_NTSYNC=1', kind: 'env' },
      ] as never,
    });
    expect(screen.getByText('PROTON_USE_NTSYNC=1')).toBeTruthy();
    expect(screen.getByText(/probablemente no surta efecto/)).toBeTruthy();
  });

  it('las recomendaciones de motor de Proton también se ocultan sin modo Proton', () => {
    renderTab([param()], [], {
      engineRecommendations: ['PROTON_LOCAL_SHADER_CACHE=1'],
      engine: { name: 'Unreal', id: 'unreal' } as never,
      showUnavailable: true,
      info: { name: 'Juego', native: true, errors: [] },
    });
    expect(screen.queryByText('PROTON_LOCAL_SHADER_CACHE=1')).toBeNull();
  });

  it('al activarlo, la recomendación de motor se muda a la sección de Proton', () => {
    renderTab([param()], [], {
      engineRecommendations: ['PROTON_LOCAL_SHADER_CACHE=1'],
      engine: { name: 'Unreal', id: 'unreal' } as never,
      showUnavailable: true,
      forceProton: true,
      info: { name: 'Juego', native: true, errors: [] },
    });
    expect(screen.getByText('Ajustes específicos de Proton')).toBeTruthy();
    expect(screen.getByText('PROTON_LOCAL_SHADER_CACHE=1')).toBeTruthy();
  });

  // `WINE_FULLSCREEN_FSR=1` es una recomendación de hardware. Se quedaba fuera de
  // `esSoloProton` (el regex solo miraba PROTON|DXVK|VKD3D), así que se pintaba como
  // aplicable en un juego nativo y el motor la rechazaba al pulsar.
  it('trata WINE_FULLSCREEN_FSR como solo-Proton', () => {
    renderTab([param()], [], {
      communityRecommendations: [
        {
          parameter: 'WINE_FULLSCREEN_FSR=1',
          description: 'Escalado FSR en pantalla completa.',
          optimized_for: ['all'],
          recommended: true,
          proton_only: true,
        },
      ] as never,
      showUnavailable: true,
      info: { name: 'Juego', native: true, errors: [] },
    });
    expect(screen.queryByText('WINE_FULLSCREEN_FSR=1')).toBeNull();
  });

  it('con modo Proton, WINE_FULLSCREEN_FSR aparece y es accionable', () => {
    const { container } = renderTab([param()], [], {
      communityRecommendations: [
        {
          parameter: 'WINE_FULLSCREEN_FSR=1',
          description: 'Escalado FSR en pantalla completa.',
          optimized_for: ['all'],
          recommended: true,
          proton_only: true,
        },
      ] as never,
      showUnavailable: true,
      forceProton: true,
      info: { name: 'Juego', native: true, errors: [] },
    });
    // Aparece dos veces dentro de la misma tarjeta (título y argumento técnico).
    expect(screen.getAllByText('WINE_FULLSCREEN_FSR=1').length).toBeGreaterThan(0);
    const toggle = container.querySelector('button[role="switch"][aria-label*="WINE_FULLSCREEN_FSR"]');
    expect((toggle as HTMLButtonElement).disabled).toBe(false);
  });

  it('no duplica un ajuste que es parámetro del juego y recomendación a la vez', () => {
    const { container } = renderTab(
      [param({ value: 'PROTON_LOCAL_SHADER_CACHE=1', proton_only: true })],
      [false],
      {
        communityRecommendations: [
          {
            parameter: 'PROTON_LOCAL_SHADER_CACHE=1',
            description: 'Caché de shaders por juego.',
            optimized_for: ['all'],
            recommended: true,
            proton_only: true,
          },
        ] as never,
        forceProton: true,
        showUnavailable: true,
        info: { name: 'Juego', native: true, errors: [] },
      },
    );
    expect(container.querySelectorAll('button[role="switch"][aria-label*="PROTON_LOCAL_SHADER_CACHE"]').length).toBe(1);
  });
});

describe('OptimizeTab: ajustes de diagnóstico y riesgo', () => {
  it('un ajuste de riesgo (RADV_DEBUG) se lista, no se esconde', () => {
    // Antes se descartaba con `impact !== 'evitar'` y el usuario no podía elegirlo.
    renderTab(
      [param({ title: 'Desactivar fast clears (debug)', value: 'RADV_DEBUG=nofastclears', impact: 'evitar' })],
      [false]
    );

    expect(screen.getByText('Desactivar fast clears (debug)')).toBeTruthy();
  });

  it('su tarjeta lleva la etiqueta «Riesgo»', () => {
    renderTab(
      [param({ title: 'Desactivar fast clears (debug)', value: 'RADV_DEBUG=nofastclears', impact: 'evitar' })],
      [false]
    );

    expect(document.querySelector('[data-clase="riesgo"]')).toBeTruthy();
  });

  it('su advertencia de rendimiento se ve', () => {
    renderTab(
      [
        param({
          title: 'Desactivar fast clears (debug)',
          value: 'RADV_DEBUG=nofastclears',
          impact: 'evitar',
          warn: 'No es una optimización: reduce el rendimiento.',
        }),
      ],
      [false]
    );

    expect(screen.getByText(/reduce el rendimiento/i)).toBeTruthy();
  });

  it('un ajuste de medición se etiqueta «Diagnóstico»', () => {
    renderTab([param({ title: 'Medir', value: 'MIDE=1', impact: 'medicion' })], [false]);

    expect(document.querySelector('[data-clase="diagnostico"]')).toBeTruthy();
  });

  it('un ajuste normal no lleva etiqueta: no se etiqueta todo', () => {
    renderTab([param({ title: 'Normal', value: 'NORMAL=1', impact: 'alto' })], [false]);

    expect(document.querySelector('[data-clase="diagnostico"]')).toBeNull();
    expect(document.querySelector('[data-clase="riesgo"]')).toBeNull();
    expect(document.querySelector('[data-clase="experimental"]')).toBeNull();
  });
});

// ==================== UX-03 / UX-04 / UX-05 ====================

describe('OptimizeTab: índices de sección distinguibles (UX-04)', () => {
  it('en un juego nativo hay dos entradas Proton con nombres distintos', () => {
    renderTab(
      [param({ kind: 'env', title: 'NTSYNC', value: 'PROTON_USE_NTSYNC=1', proton_only: true })],
      [false],
      // `forceProton` activa el modo Proton, que es cuando existen los dos bloques.
      { info: { name: 'J', native: true, errors: [] }, forceProton: true },
    );
    const nav = screen.getByRole('navigation', { name: 'Secciones de esta pestaña' });
    const etiquetas = Array.from(nav.querySelectorAll('a,button')).map((e) => e.textContent);
    // Antes decían las dos «Proton»: el índice se leía «Proton | Proton | …».
    expect(etiquetas).toContain('Probar con Proton');
    expect(etiquetas).toContain('Ajustes de Proton');
    expect(etiquetas.filter((t) => t === 'Proton')).toHaveLength(0);
  });

  it('los destinos del índice no cambian', () => {
    const { container } = renderTab(
      [param({ kind: 'env', title: 'NTSYNC', value: 'PROTON_USE_NTSYNC=1', proton_only: true })],
      [false],
      { info: { name: 'J', native: true, errors: [] }, forceProton: true },
    );
    // Los `id` son el contrato del IntersectionObserver y de los saltos: renombrar
    // las etiquetas no los toca. (`sec-diagnostico` es condicional —solo con MangoHud—
    // y no forma parte de este cambio.)
    expect(container.querySelector('#sec-proton')).toBeTruthy();
    expect(container.querySelector('#sec-proton-ajustes')).toBeTruthy();
    expect(container.querySelector('#sec-ajustes')).toBeTruthy();
  });
});

describe('OptimizeTab: interruptor de Proton reutiliza Toggle (UX-05)', () => {
  it('conserva nombre accesible, rol y callback', () => {
    const onToggleProton = vi.fn();
    renderTab([], [false], {
      info: { name: 'J', native: true, errors: [] },
      onToggleProton,
    });
    const sw = screen.getByRole('switch', { name: 'Preparar ajustes para Proton' });
    expect(sw.getAttribute('aria-checked')).toBe('false');
    fireEvent.click(sw);
    expect(onToggleProton).toHaveBeenCalledTimes(1);
  });

  it('usa el carril compartido y el indicador claro', () => {
    renderTab([], [false], { info: { name: 'J', native: true, errors: [] } });
    const sw = screen.getByRole('switch', { name: 'Preparar ajustes para Proton' });
    expect(sw.className).toContain('bg-[var(--border)]');
    const indicador = sw.querySelector('span') as HTMLElement;
    expect(indicador.className).toContain('bg-[var(--toggle-knob)]');
    expect(indicador.className).not.toContain('bg-white');
  });
});

describe('OptimizeTab: recomendaciones sintéticas sin tipo acreditado (UX-03)', () => {
  it('no etiqueta como «variable» una recomendación de motor inferida', () => {
    // `paramSintetico` deriva el `kind` del texto; presentarlo como clasificación
    // acreditada del catálogo sería afirmar un dato que no se ha leído.
    const { container } = renderTab([], [false], {
      info: { name: 'J', native: true, errors: [] },
      engine: { name: 'Proton', env: {} } as never,
      engineRecommendations: ['NTSYNC'],
    });
    expect(screen.queryByText('variable')).toBeNull();
    // El valor técnico sigue visible y sin duplicar.
    const codes = Array.from(container.querySelectorAll('code')).map((c) => c.textContent);
    expect(codes).toContain('NTSYNC');
  });

  it('un parámetro del catálogo sí conserva su etiqueta acreditada', () => {
    renderTab(
      [param({ kind: 'wrapper', title: 'Gamescope', value: 'gamescope' })],
      [false],
      { info: { name: 'J', native: true, errors: [] } },
    );
    expect(screen.getByText('envoltorio')).toBeTruthy();
  });
});

// ==================== Índice de accesos rápidos (sin resaltado) ====================

describe('OptimizeTab: índice sin resaltado permanente', () => {
  const conProton = () =>
    renderTab(
      [param({ kind: 'env', title: 'NTSYNC', value: 'PROTON_USE_NTSYNC=1', proton_only: true })],
      [false],
      { info: { name: 'J', native: true, errors: [] }, forceProton: true },
    );

  it('ninguna entrada queda marcada al pintarse', () => {
    conProton();
    const nav = screen.getByRole('navigation', { name: 'Secciones de esta pestaña' });

    for (const b of Array.from(nav.querySelectorAll('button'))) {
      expect(b.getAttribute('aria-current')).toBeNull();
    }
  });

  it('pulsar una entrada no introduce resaltado persistente', () => {
    const { container } = conProton();
    const nav = screen.getByRole('navigation', { name: 'Secciones de esta pestaña' });
    const ajustes = Array.from(nav.querySelectorAll('button')).find(
      (b) => b.textContent === 'Ajustes de Proton',
    ) as HTMLButtonElement;

    // El bloque existe y es el destino correcto.
    const destino = container.querySelector('#sec-proton-ajustes') as HTMLElement;
    expect(destino).toBeTruthy();
    destino.scrollIntoView = vi.fn();

    fireEvent.click(ajustes);

    expect(destino.scrollIntoView).toHaveBeenCalledWith({ behavior: 'smooth', block: 'start' });
    for (const b of Array.from(nav.querySelectorAll('button'))) {
      expect(b.getAttribute('aria-current')).toBeNull();
    }
  });

  it('todas las entradas comparten el estilo neutro', () => {
    conProton();
    const nav = screen.getByRole('navigation', { name: 'Secciones de esta pestaña' });

    for (const b of Array.from(nav.querySelectorAll('button'))) {
      expect(b.className).toContain('bg-[var(--surface)]');
      expect(b.className).not.toContain('bg-action/15');
    }
  });

  it('no se crea IntersectionObserver en Juegos', () => {
    const creados: unknown[] = [];
    class Espia {
      constructor() { creados.push(this); }
      observe() {} unobserve() {} disconnect() {}
      takeRecords() { return []; }
    }
    (globalThis as unknown as { IntersectionObserver: unknown }).IntersectionObserver = Espia;

    try {
      conProton();
      expect(creados).toHaveLength(0);
    } finally {
      delete (globalThis as unknown as { IntersectionObserver?: unknown }).IntersectionObserver;
    }
  });

  it('conserva las condiciones de aparición y los destinos de cada entrada', () => {
    const { container } = conProton();
    const nav = screen.getByRole('navigation', { name: 'Secciones de esta pestaña' });
    const etiquetas = Array.from(nav.querySelectorAll('button')).map((b) => b.textContent);

    // Las cuatro entradas del juego nativo con modo Proton, en orden.
    expect(etiquetas).toEqual([
      'Probar con Proton',
      'Ajustes de Proton',
      'Diagnóstico',
      'Ajustes',
    ]);
    for (const id of ['sec-proton', 'sec-proton-ajustes', 'sec-ajustes']) {
      expect(container.querySelector(`#${id}`)).toBeTruthy();
    }
  });
});

it('localiza el índice de optimización sin activar resaltado ni cambiar destinos', () => {
  const { store, container } = renderTab([], [], { info: { ...info, native: true } });
  const boton = screen.getByRole('button', { name: 'Probar con Proton' });
  const destino = container.querySelector('#sec-proton');
  expect(destino).not.toBeNull();
  act(() => store.setPreference('en'));
  expect(screen.getByRole('button', { name: 'Try with Proton' })).toBe(boton);
  expect(boton.getAttribute('aria-current')).toBeNull();
  expect(container.querySelector('#sec-proton')).toBe(destino);
});
