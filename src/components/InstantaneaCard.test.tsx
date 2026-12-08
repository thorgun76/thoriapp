import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';

afterEach(cleanup);
import { InstantaneaCard } from './InstantaneaCard';
import type { Benchmark, ConfiguracionCapturada, SesionDeEjecucion, SnapshotConfig } from '../lib/types';

// La tarjeta pide la sesión de la prueba al desplegarse. Se simula la API para no depender
// de Tauri y para poder comprobar con qué se la llama.
vi.mock('../lib/api', () => ({
  api: { sesionDeBenchmark: vi.fn().mockResolvedValue(null) },
}));
import { api } from '../lib/api';

/**
 * Subfase 5.2: la tarjeta de configuración histórica.
 *
 * Lo que se comprueba aquí no es el dibujo, sino las dos reglas que sostienen la
 * funcionalidad: un hueco histórico nunca se rellena con datos actuales, y lo configurado
 * nunca se presenta como si se hubiera verificado durante la grabación.
 */

function snapshot(over: Partial<SnapshotConfig> = {}): SnapshotConfig {
  return {
    version: 1,
    identidad: {
      appid_real: 1623730,
      benchmark_id: 'b1',
      numero_prueba: 3,
      fecha: '2026-11-24 19:20:05',
    },
    configuracion: {
      comando_confirmado: {
        valor: 'mangohud %command%',
        procedencia: 'motor_rust',
      },
      revision_motor: 7,
      opciones_steam: {
        valor: 'mangohud %command%',
        procedencia: 'leido_de_steam',
      },
      perfil_id: 'perfil-1',
      perfil_nombre: {
        valor: 'Rendimiento',
        procedencia: 'configurado_en_thoriapp',
      },
      cambios_sin_guardar: false,
      modo_proton: { valor: false, procedencia: 'configurado_en_thoriapp' },
      ejecucion_verificada: null,
    },
    entorno: {
      gpu: { valor: 'AMD Radeon RX 6800', procedencia: 'detectado_en_sistema' },
      cpu: { valor: 'AMD Ryzen 7 5800X', procedencia: 'detectado_en_sistema' },
      ram_gb: { valor: 32, procedencia: 'detectado_en_sistema' },
      kernel: { valor: '6.8.0', procedencia: 'detectado_en_sistema' },
      driver: null,
      mesa: { valor: '24.0.9', procedencia: 'detectado_en_sistema' },
      proton_seleccionado: null,
      build_id: null,
      log_interval_ms: { valor: 100, procedencia: 'detectado_en_sistema' },
    },
    hardware_grabacion: null,
    resumen_mangohud: null,
    capturado_en: '2026-11-24 19:25:00',
    posterior_a_la_grabacion: true,
    ...over,
  };
}

function bench(over: Partial<Benchmark> = {}): Benchmark {
  return {
    id: 'b1',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-24 19:20:05',
    avg_fps: 60,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 40,
    frame_time_avg: 16.6,
    number: 3,
    snapshot: snapshot(),
    ...over,
  } as Benchmark;
}

const abrir = () => {
  fireEvent.click(screen.getByRole('button', { name: /Configuración registrada/i }));
};

/**
 * Prueba 1. Un benchmark sin instantánea lo dice y no se rellena.
 */
describe('instantánea ausente (Prueba 1)', () => {
  it('s52 un benchmark antiguo dice «Instantánea no disponible»', () => {
    render(<InstantaneaCard bench={bench({ snapshot: null })} />);

    expect(screen.getByText('Instantánea no disponible')).toBeTruthy();
    // Y explica por qué no se completa con los datos de hoy.
    expect(screen.getByText(/No se completa con los datos actuales/i)).toBeTruthy();
    // No se inventa ninguna sección de configuración.
    expect(screen.queryByText(/Configuración registrada/i)).toBeNull();
  });
});

/**
 * Prueba 2. La sección arranca plegada y se despliega al pedirlo.
 */
describe('sección plegable (Prueba 2)', () => {
  it('s52 arranca cerrada y muestra el comando al abrirla', () => {
    render(<InstantaneaCard bench={bench()} />);

    const boton = screen.getByRole('button', { name: /Configuración registrada/i });
    expect(boton.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryAllByText('mangohud %command%')).toHaveLength(0);

    abrir();

    expect(boton.getAttribute('aria-expanded')).toBe('true');
    // Dos veces a propósito: el comando confirmado y las opciones de Steam del mismo texto.
    expect(screen.getAllByText('mangohud %command%')).toHaveLength(2);
  });
});

/**
 * Prueba 3. El comando se enseña literal y con su procedencia: lo que Thoriapp proponía
 * no es lo que Steam ejecutó.
 */
describe('comando confirmado (Prueba 3)', () => {
  it('s52 muestra el comando del motor sin presentarlo como ejecutado', () => {
    render(<InstantaneaCard bench={bench()} />);
    abrir();

    const comando = screen.getAllByText('mangohud %command%')[0];
    expect(comando.tagName.toLowerCase()).toBe('code');
    expect(comando.className).toContain('font-mono');
    // La procedencia del comando confirmado no se distingue por texto: el bloque del
    // comando ya dice «confirmado por Thoriapp» y un distintivo más sería ruido. Lo que sí
    // debe verse es la advertencia de que no es prueba de ejecución.
    expect(screen.getByText(/No prueba que Steam lo ejecutara/i)).toBeTruthy();
  });

  it('s52 sin comando registrado lo dice, sin inventarlo', () => {
    const snap = snapshot();
    snap.configuracion.comando_confirmado = null;
    render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
    abrir();

    expect(screen.getByText(/No se registró el comando de este juego/i)).toBeTruthy();
  });
});

/**
 * Prueba 4. Proton y ejecución real: la distinción del punto 10.
 */
describe('proton configurado ≠ verificado (Prueba 4)', () => {
  it('s52 dice «no verificado» y no presume de ejecución', () => {
    const snap = snapshot();
    snap.configuracion.modo_proton = {
      valor: true,
      procedencia: 'configurado_en_thoriapp',
    };
    render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
    abrir();

    expect(screen.getByText('Sí')).toBeTruthy();
    expect(screen.getAllByText('Configurado en Thoriapp').length).toBeGreaterThan(0);
    // Nunca se afirma que se ejecutara: no existe el distintivo de verificado.
    expect(screen.queryByText('Verificado en ejecución')).toBeNull();
    expect(screen.getByText(/no verificado/i)).toBeTruthy();
  });
});

/**
 * Prueba 5. Los huecos del entorno se dicen, no se rellenan.
 */
describe('datos ausentes del entorno (Prueba 5)', () => {
  it('s52 muestra y no rellena el driver, Proton ni el BuildID', () => {
    render(<InstantaneaCard bench={bench()} />);
    abrir();

    expect(screen.getByText('GPU')).toBeTruthy();
    expect(screen.getByText('AMD Radeon RX 6800')).toBeTruthy();
    expect(screen.getAllByText('No registrado').length).toBe(2);
    expect(screen.getByText('No disponible')).toBeTruthy();
  });

  it('s52 el intervalo de MangoHud se enseña en milisegundos', () => {
    render(<InstantaneaCard bench={bench()} />);
    abrir();
    expect(screen.getByText('100 ms')).toBeTruthy();
  });
});

/**
 * Prueba 6. La captura es posterior a la grabación y se dice.
 */
describe('momento de la captura (Prueba 6)', () => {
  it('s52 avisa de que se capturó después de grabar', () => {
    render(<InstantaneaCard bench={bench()} />);
    abrir();

    expect(screen.getByText(/después/i)).toBeTruthy();
    expect(screen.getByText(/No atestigua qué estuvo activo durante ella/i)).toBeTruthy();
  });
});

/**
 * Prueba 7. La cabecera resume sin abrir: perfil y AppID real.
 */
describe('cabecera de la instantánea (Prueba 7)', () => {
  it('s52 resume perfil y AppID sin desplegar', () => {
    render(<InstantaneaCard bench={bench()} />);

    const boton = screen.getByRole('button', { name: /Configuración registrada/i });
    expect(within(boton).getByText(/Perfil «Rendimiento»/)).toBeTruthy();
    expect(within(boton).getByText(/AppID 1623730/)).toBeTruthy();
  });

  it('s52 sin perfil lo dice en la cabecera', () => {
    const snap = snapshot();
    snap.configuracion.perfil_nombre = null;
    snap.configuracion.perfil_id = null;
    render(<InstantaneaCard bench={bench({ snapshot: snap })} />);

    expect(screen.getByText(/Sin perfil cargado/)).toBeTruthy();
  });
});

/**
 * Prueba 8. Copiar el comando es opcional y no rompe si no hay manejador.
 */
describe('copiar el comando (Prueba 8)', () => {
  it('s52 copia el comando literal', () => {
    const onCopy = vi.fn();
    render(<InstantaneaCard bench={bench()} onCopy={onCopy} />);
    abrir();

    fireEvent.click(screen.getByRole('button', { name: /Copiar/i }));
    expect(onCopy).toHaveBeenCalledWith('mangohud %command%');
  });

  it('s52 sin manejador no ofrece el botón', () => {
    render(<InstantaneaCard bench={bench()} />);
    abrir();
    expect(screen.queryByRole('button', { name: /Copiar/i })).toBeNull();
  });
});

/**
 * Incremento de cierre de 5.2: el equipo que registró MangoHud va separado del actual.
 */
describe('equipo de la grabación frente al actual (cierre 5.2)', () => {
  const grabacion = {
    os: { valor: 'Steam Runtime 4', procedencia: 'registrado_por_mangohud' },
    cpu: { valor: 'AMD Ryzen 5 5600X', procedencia: 'registrado_por_mangohud' },
    gpu: { valor: 'AMD Radeon RX 6600 (RADV NAVI23)', procedencia: 'registrado_por_mangohud' },
    ram_kib: { valor: 32777068, procedencia: 'registrado_por_mangohud' },
    ram_gib: { valor: 31.26, procedencia: 'registrado_por_mangohud' },
    kernel: { valor: '7.3.5-2-cachyos', procedencia: 'registrado_por_mangohud' },
    driver: null,
    cpuscheduler: { valor: 'performance', procedencia: 'registrado_por_mangohud' },
    intervalo_muestreo_ms: { valor: 100, procedencia: 'registrado_por_mangohud' },
  } as const;

  // C.1.B: leer `LaunchOptions` de Steam dice qué había configurado, no qué se ejecutó.
// La tarjeta no puede dejar que esa línea se lea como prueba de ejecución.
it('c1b la línea de Steam no se presenta como prueba de ejecución', () => {
  const snap = snapshot();
  snap.configuracion.ejecucion_verificada = null;
  render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
  abrir();

  // Lo que hay configurado en Steam se muestra con su procedencia...
  expect(screen.getAllByText('mangohud %command%').length).toBeGreaterThan(0);
  // ...pero no se afirma que se ejecutara.
  const texto = document.body.textContent ?? '';
  expect(texto).not.toMatch(/Steam lo ejecutó/i);
  expect(texto).toMatch(/no prueba que Steam lo ejecutara/i);
});

// C.1.B: sin evidencia de ejecución, la ejecución real no se da por buena.
it('c1b sin evidencia de ejecución no se acredita la ejecución real', () => {
  const snap = snapshot();
  snap.configuracion.ejecucion_verificada = null;
  render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
  abrir();
  // El texto real de la tarjeta: «Modo de ejecución real: no verificado».
  expect(document.body.textContent ?? '').toMatch(/no verificado/i);
});

it('s52 muestra el bloque de la grabación con su procedencia', () => {
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacion as never }) })} />);
    abrir();

    expect(screen.getByText('Equipo durante la grabación')).toBeTruthy();
    expect(screen.getByText('AMD Ryzen 5 5600X')).toBeTruthy();
    expect(screen.getAllByText('Registrado por MangoHud').length).toBeGreaterThan(0);
  });

  it('s52 el runtime de Steam se etiqueta como entorno, no como distribución', () => {
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacion as never }) })} />);
    abrir();

    expect(screen.getByText('Steam Runtime 4')).toBeTruthy();
    expect(screen.getByText(/runtime de Steam, no tu distribución/i)).toBeTruthy();
  });

  it('s52 sin hardware de la grabación se dice desconocido y no se rellena con el actual', () => {
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ hardware_grabacion: null }) })} />);
    abrir();

    expect(screen.getByText(/no traía datos del equipo/i)).toBeTruthy();
    // El equipo actual sigue visible, pero en su propio bloque.
    expect(screen.getByText('Equipo al analizar')).toBeTruthy();
    expect(screen.getByText('AMD Ryzen 7 5800X')).toBeTruthy();
  });

  // ── C.1.C (H3): la compatibilidad la decide Rust, no una comparación de cadenas ──
  //
  // Las tres pruebas siguientes sustituyen a las dos anteriores («avisa si difiere del
  // actual» y «sin diferencias no avisa»). Aquellas fijaban la inferencia local que H3
  // elimina: deducir incompatibilidad comparando CPU/GPU/kernel con `trim()` contra el
  // equipo de hoy. No es que hayan cambiado de criterio: es que el criterio era un error
  // (mezclaba contexto de software con hardware y usaba el equipo actual como referencia).
  // Se conserva lo que sí era correcto: los valores declarados se siguen mostrando.

  it('c1c_un kernel distinto no se presenta como hardware incompatible', () => {
    // Al mismo equipo con otro kernel: la condición de Rust es `compatible`.
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacion as never }) })}
        hardwareDeclarado="compatible"
      />
    );
    abrir();

    expect(screen.queryByText(/hardware declarado es diferente/i)).toBeNull();
    expect(screen.queryByText(/no hay información suficiente para acreditar la compatibilidad del hardware declarado/i)).toBeNull();
    // Los valores declarados siguen visibles, incluido el kernel de la grabación.
    expect(screen.getByText('AMD Radeon RX 6600 (RADV NAVI23)')).toBeTruthy();
    expect(screen.getByText('AMD Ryzen 5 5600X')).toBeTruthy();
  });

  it('c1c_hardware incompatible lo dice con la condición de Rust', () => {
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacion as never }) })}
        hardwareDeclarado="incompatible"
      />
    );
    abrir();

    expect(screen.getByText(/hardware declarado es diferente/i)).toBeTruthy();
  });

  it('c1c_hardware desconocido no se convierte en compatible aunque las cadenas coincidan', () => {
    // Las cadenas son idénticas a las del equipo actual y aun así Rust no acredita nada:
    // coincidir en el texto no demuestra que fuera el mismo montaje.
    const igualAlActual = {
      ...grabacion,
      cpu: { valor: 'AMD Ryzen 7 5800X', procedencia: 'registrado_por_mangohud' },
      gpu: { valor: 'AMD Radeon RX 6800', procedencia: 'registrado_por_mangohud' },
      kernel: { valor: '6.8.0', procedencia: 'registrado_por_mangohud' },
    };
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: igualAlActual as never }) })}
        hardwareDeclarado="desconocido"
      />
    );
    abrir();

    expect(screen.getByText(/no hay información suficiente para acreditar la compatibilidad del hardware declarado/i)).toBeTruthy();
  });

  it('c1c_una_grabacion_suelta_no_inventa_una_condicion', () => {
    // Sin `hardwareDeclarado` (no forma parte de una comparación evaluada) no hay aviso ni
    // condición: no se supone nada.
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacion as never }) })} />);
    abrir();

    expect(screen.queryByText(/hardware declarado es diferente/i)).toBeNull();
    expect(screen.queryByText(/no hay información suficiente para acreditar la compatibilidad del hardware declarado/i)).toBeNull();
  });

  it('c1c_comprobacion_no_registrada_no_se_presenta_como_incompatible', () => {
    // `null` = no registrada (evaluación anterior a C.1.C). No es incompatibilidad.
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacion as never }) })}
        hardwareDeclarado={null}
      />
    );
    abrir();

    expect(screen.queryByText(/hardware declarado es diferente/i)).toBeNull();
    expect(screen.queryByText(/no hay información suficiente para acreditar la compatibilidad del hardware declarado/i)).toBeNull();
  });
});

/**
 * El resumen de MangoHud se muestra como fuente aparte, nunca mezclado con Thoriapp.
 */
describe('resumen de MangoHud (cierre 5.2)', () => {
  const resumen = {
    valores: [
      ['Average FPS', 60.4],
      ['1% Min FPS', 26.4349],
      ['0.1% Min FPS', 17.8632],
      ['97% Percentile FPS', 89.1928],
    ] as Array<[string, number]>,
    capturado_en: '2026-11-24 19:25:00',
  };

  it('s52 muestra el resumen con su propia metodología declarada', () => {
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ resumen_mangohud: resumen }) })} />);
    abrir();

    expect(screen.getByText('Resumen de MangoHud')).toBeTruthy();
    expect(screen.getByText(/No son las cifras de Thoriapp/i)).toBeTruthy();
    expect(screen.getByText('60.4')).toBeTruthy();
    expect(screen.getByText('26.4349')).toBeTruthy();
  });

  it('s52 sin resumen no aparece la sección', () => {
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ resumen_mangohud: null }) })} />);
    abrir();
    expect(screen.queryByText('Resumen de MangoHud')).toBeNull();
  });
});

/**
 * C.1.D.3: modo **exclusivamente registrado**.
 *
 * El detalle individual promete que abrir una grabación no consulta nada fuera de lo
 * persistido. `sessions.json` es estado vivo —puede haberse recortado o borrado desde que se
 * guardó la prueba— así que la consulta se apaga en ese modo, incluso al desplegar.
 *
 * Lo que se fija aquí:
 *
 *  - el valor predeterminado conserva el comportamiento de siempre (pide la sesión);
 *  - en modo registrado **no** se pide nunca, ni al desplegar;
 *  - y por tanto **no** se usa la frase «no consta una ejecución observada», que sería la
 *    conclusión de una consulta que no se ha hecho.
 */
describe('InstantaneaCard · modo exclusivamente registrado (C.1.D.3)', () => {
  it('el modo predeterminado sigue pidiendo la sesión al desplegar', async () => {
    const { sesionDeBenchmark } = vi.mocked(api);
    sesionDeBenchmark.mockClear();
    sesionDeBenchmark.mockResolvedValue(null);

    render(<InstantaneaCard bench={bench()} />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    await vi.waitFor(() => expect(sesionDeBenchmark).toHaveBeenCalledWith('b1'));
    // Y con la respuesta, el texto de ausencia de siempre.
    expect(await screen.findByText(/No consta una ejecución observada/)).toBeTruthy();
  });

  it('con soloRegistrado no consulta la sesión al desplegar', async () => {
    const { sesionDeBenchmark } = vi.mocked(api);
    sesionDeBenchmark.mockClear();

    render(<InstantaneaCard bench={bench()} soloRegistrado />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    // Se deja correr el ciclo de efectos para que un encolado tardío no pase desapercibido.
    await Promise.resolve();
    expect(sesionDeBenchmark).not.toHaveBeenCalled();
  });

  it('con soloRegistrado no presenta la ausencia de sesión como si se hubiera consultado', () => {
    render(<InstantaneaCard bench={bench()} soloRegistrado />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(screen.queryByText(/No consta una ejecución observada/)).toBeNull();
    expect(screen.getByText(/no consulta sesiones de ejecución/)).toBeTruthy();
  });

  it('con soloRegistrado enseña el enlace y la asociación registrados en la grabación', () => {
    render(
      <InstantaneaCard
        bench={bench({ sesion_id: 'ses_1', asociacion_sesion: 'verificada' })}
        soloRegistrado
      />
    );
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(screen.getByText('ses_1')).toBeTruthy();
    expect(screen.getByText('verificada')).toBeTruthy();
    // Un enlace no acredita ejecución verificada, y se dice. El texto está partido en varias
    // líneas de JSX, así que se comprueba sobre el contenido del documento y no por nodo.
    expect(document.body.textContent).toMatch(/tampoco acredita una ejecución verificada/);
  });

  it('con soloRegistrado y sin asociación, no le supone acreditación', () => {
    render(<InstantaneaCard bench={bench({ sesion_id: null })} soloRegistrado />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(screen.getByText(/No consta una sesión enlazada/)).toBeTruthy();
    expect(screen.getByText(/no se le supone acreditada/)).toBeTruthy();
  });

  it('con soloRegistrado se ve igualmente la configuración y el hardware registrados', () => {
    render(<InstantaneaCard bench={bench()} soloRegistrado />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    // La instantánea persistida se sigue presentando: es lo único que se lee.
    expect(screen.getByText(/AMD Radeon RX 6800/)).toBeTruthy();
    expect(screen.getByText(/AMD Ryzen 7 5800X/)).toBeTruthy();
  });
});

/**
 * Subfase 5.3: la tarjeta dice qué se pudo observar de la ejecución.
 *
 * La tentación aquí es escribir «el juego no estaba corriendo» cuando el observador no ve
 * nada (contenedor, permisos). Las pruebas fijan lo contrario: sin evidencia, la tarjeta
 * habla de lo que falta, no de lo que pasó.
 */
describe('InstantaneaCard · sesión de ejecución (5.3)', () => {
  it('no pide la sesión hasta que se despliega', async () => {
    const { sesionDeBenchmark } = vi.mocked(api);
    sesionDeBenchmark.mockClear();
    render(<InstantaneaCard bench={bench()} />);
    expect(sesionDeBenchmark).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { expanded: false }));
    // Se pide exactamente una vez, para la prueba que se está mirando.
    await vi.waitFor(() => expect(sesionDeBenchmark).toHaveBeenCalledWith('b1'));
  });

  it('con sesión observada, dice cuándo se vio el juego', async () => {
    vi.mocked(api).sesionDeBenchmark.mockResolvedValue({
      id: 'ses_1',
      tipo: 'observada',
      identidad: {
        appid: 1623730,
        origen: 'entorno_del_proceso',
        candidatos: [1623730],
        nombre_observado: 'Palworld-Win64-Shipping',
        evidencia: ['SteamAppId y SteamGameId coinciden en 1623730'],
      },
      proceso: {
        pid: 4242,
        inicio_del_proceso: '2026-11-24 18:00:00',
        primera_observacion: '2026-11-24 18:00:05',
        ejecutable: 'Palworld-Win64-Shipping.exe',
        appid_del_entorno: { steam_app_id: '1623730', steam_game_id: '1623730' },
        bajo_proton: true,
        hijo_de_steam: null,
      },
      evidencia_proceso: 'observada',
      configuracion_inicial: null,
      grabaciones: ['b1'],
      abierta_en: '2026-11-24 18:00:05',
      ultima_observacion: '2026-11-24 18:40:05',
      cerrada_en: '2026-11-24 18:45:00',
    });
    render(<InstantaneaCard bench={bench()} />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(await screen.findByText(/Se vio el juego en ejecución/)).toBeTruthy();
    expect(screen.getByText(/Palworld-Win64-Shipping\.exe/)).toBeTruthy();
    expect(screen.getByText(/hasta 2026-11-24 18:45:00/)).toBeTruthy();
    // Proton observado no demuestra que cada ajuste estuviera activo. El texto está partido
    // por el `<span>` del «no», así que se busca sobre el nodo padre.
    expect(screen.getByText(/El proceso iba bajo Proton/).textContent).toMatch(/no confirma/);
  });

  it('sin sesión, no afirma que el juego no corriera', async () => {
    vi.mocked(api).sesionDeBenchmark.mockResolvedValue(null);
    render(<InstantaneaCard bench={bench()} />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(await screen.findByText(/No consta una ejecución observada/)).toBeTruthy();
    expect(screen.queryByText(/no estaba corriendo/i)).toBeNull();
    expect(screen.queryByText(/no se está ejecutando/i)).toBeNull();
  });

  it('una agrupación sin proceso no se presenta como observada', async () => {
    vi.mocked(api).sesionDeBenchmark.mockResolvedValue({
      id: 'g1',
      tipo: 'agrupada_sin_proceso',
      identidad: {
        appid: 251570,
        origen: 'inferido_por_nombre',
        candidatos: [251570],
        nombre_observado: '7DaysToDie',
        evidencia: [],
      },
      proceso: null,
      evidencia_proceso: 'sin_visibilidad',
      configuracion_inicial: null,
      grabaciones: [],
      abierta_en: '2026-11-24 18:00:00',
      ultima_observacion: null,
      cerrada_en: null,
    });
    render(<InstantaneaCard bench={bench()} />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(await screen.findByText(/sin proceso identificado/i)).toBeTruthy();
    expect(screen.queryByText(/Se vio el juego en ejecución/)).toBeNull();
  });
});

/**
 * Prueba extra (5.3): el AppID llega resuelto desde Rust, con su procedencia.
 *
 * Regresión del fallo real de la prueba 15: la cabecera decía «AppID desconocido» aunque
 * la sesión asociada tenía el AppID 1623730. Rust ya lo resuelve desde la sesión; aquí se
 * comprueba que la tarjeta lo enseña y no lo da por supuesto.
 */
describe('AppID resuelto (5.3)', () => {
  it('muestra el AppID observado en el proceso con su procedencia', () => {
    const snap = snapshot({
      identidad: {
        appid_real: 1623730,
        appid_procedencia: 'observado_en_proceso',
        benchmark_id: 'b1',
        numero_prueba: 3,
        fecha: '2026-11-24 19:20:05',
      },
    });
    render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
    expect(screen.getByText(/AppID 1623730 \(observado en el proceso\)/)).toBeTruthy();
    expect(screen.queryByText(/AppID desconocido/)).toBeNull();
  });

  it('un AppID inferido por nombre se presenta como inferencia', () => {
    const snap = snapshot({
      identidad: {
        appid_real: 1623730,
        appid_procedencia: 'inferido',
        benchmark_id: 'b1',
        numero_prueba: 3,
        fecha: '2026-11-24 19:20:05',
      },
    });
    render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
    expect(screen.getByText(/inferido por nombre/)).toBeTruthy();
  });

  it('sin AppID conocido sigue diciendo que se desconoce', () => {
    const snap = snapshot({
      identidad: {
        appid_real: null,
        appid_procedencia: 'desconocido',
        benchmark_id: 'b1',
        numero_prueba: 3,
        fecha: '2026-11-24 19:20:05',
      },
    });
    render(<InstantaneaCard bench={bench({ snapshot: snap })} />);
    expect(screen.getByText(/AppID desconocido/)).toBeTruthy();
  });
});

/**
 * Quinta corrección de 5.3: la configuración de la sesión no es la del arranque.
 *
 * La sesión de Deskrawl empezó a las 14:16:01 y su configuración figuraba capturada a las
 * 14:20:30. La marca `posterior_al_arranque` ya venía del backend, pero **nadie la mostraba**:
 * se leía como si fuera lo puesto al empezar a jugar.
 */
describe('InstantaneaCard · configuración de la sesión posterior al arranque', () => {
  function sesionCon(configuracion_inicial: ConfiguracionCapturada | null): SesionDeEjecucion {
    return {
      id: 'ses_deskrawl',
      tipo: 'observada',
      identidad: {
        appid: 4623570,
        origen: 'entorno_del_proceso',
        candidatos: [4623570],
        nombre_observado: 'Deskrawl',
        evidencia: ['SteamAppId y SteamGameId coinciden en 4623570'],
      },
      proceso: {
        pid: 40200,
        inicio_del_proceso: '2026-11-24 14:16:00',
        primera_observacion: '2026-11-24 14:16:01',
        ejecutable: 'wine64-preloader',
        appid_del_entorno: { steam_app_id: '4623570', steam_game_id: '4623570' },
        bajo_proton: true,
        hijo_de_steam: null,
      },
      evidencia_proceso: 'observada',
      configuracion_inicial,
      grabaciones: ['b1'],
      abierta_en: '2026-11-24 14:16:01',
      ultima_observacion: '2026-11-24 14:40:01',
      cerrada_en: null,
    };
  }

  it('avisa de que la configuración se capturó después de arrancar el juego', async () => {
    vi.mocked(api).sesionDeBenchmark.mockResolvedValue(
      sesionCon({
        comando_confirmado: null,
        perfil: null,
        opciones_steam: null,
        revision_motor: null,
        capturado_en: '2026-11-24 14:20:30',
        posterior_al_arranque: true,
      })
    );
    render(<InstantaneaCard bench={bench()} />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    // Se busca el aviso propio de la sesión, no cualquier «después» de la tarjeta.
    const aviso0 = await screen.findByText(/La configuración de esta sesión se capturó/);
    // Y se dice cuándo empezó, para que la diferencia se vea sin calcularla.
    expect(aviso0.textContent).toContain('14:16:01');
    // El texto está partido por el `<strong>` del «después», así que se busca sobre el
    // nodo contenedor, igual que hace el test de Proton.
    const aviso = screen
      .getByText(/La configuración de esta sesión se capturó/)
      .closest('p') as HTMLElement;
    expect(aviso.textContent).toContain('no atestigua qué');
    expect(aviso.textContent).toContain('al empezar a jugar');
  });

  it('sin la marca no se añade el aviso', async () => {
    vi.mocked(api).sesionDeBenchmark.mockResolvedValue(
      sesionCon({
        comando_confirmado: null,
        perfil: null,
        opciones_steam: null,
        revision_motor: null,
        capturado_en: '2026-11-24 14:16:00',
        posterior_al_arranque: false,
      })
    );
    render(<InstantaneaCard bench={bench()} />);
    fireEvent.click(screen.getByRole('button', { expanded: false }));

    expect(await screen.findByText(/Se vio el juego en ejecución/)).toBeTruthy();
    expect(
      screen.queryByText(/La configuración de esta sesión se capturó/)
    ).toBeNull();
  });
});

/**
 * C.1.C (H3) — Los huecos que se parecen y no son el mismo.
 *
 * Hay tres situaciones distintas y confundirlas cambia lo que se afirma:
 *   · comprobación **no registrada** (`null`) — evaluación escrita antes de C.1.C;
 *   · condición **desconocida** recibida — se evaluó y no se acreditó;
 *   · grabación **aislada** (`undefined`) — no forma parte de ninguna comparación.
 * Solo la primera y la tercera son ausencia de dato sobre la comparación; la segunda es un
 * resultado, y esconderlo porque falte el bloque de hardware declarado lo borraría.
 */
describe('InstantaneaCard · H3, los huecos no son el mismo hueco', () => {
  // Fixture local: el `grabacion` de otro `describe` no es visible aquí, y depender de él
  // ataría estas pruebas al bloque de arriba.
  const grabacionLocal = {
    os: { valor: 'Steam Runtime 4', procedencia: 'registrado_por_mangohud' },
    cpu: { valor: 'AMD Ryzen 5 5600X', procedencia: 'registrado_por_mangohud' },
    gpu: { valor: 'AMD Radeon RX 6600 (RADV NAVI23)', procedencia: 'registrado_por_mangohud' },
    ram_gib: { valor: 31.26, procedencia: 'registrado_por_mangohud' },
    kernel: { valor: '7.3.5-2-cachyos', procedencia: 'registrado_por_mangohud' },
    driver: null,
    cpuscheduler: { valor: 'performance', procedencia: 'registrado_por_mangohud' },
    intervalo_muestreo_ms: { valor: 100, procedencia: 'registrado_por_mangohud' },
  } as const;

  it('c1c_comprobacion_no_registrada_y_grabacion_aislada_se_distinguen', () => {
    // `null`: hay comparación, pero el campo no existía cuando se guardó.
    const noRegistrada = render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacionLocal as never }) })}
        hardwareDeclarado={null}
      />
    );
    abrir();
    expect(noRegistrada.container.textContent ?? '').not.toMatch(/hardware declarado es diferente/i);
    expect(noRegistrada.container.textContent ?? '').not.toMatch(/no hay información suficiente para acreditar/i);
    noRegistrada.unmount();

    // `undefined`: no hay comparación de la que hablar.
    render(<InstantaneaCard bench={bench({ snapshot: snapshot({ hardware_grabacion: grabacionLocal as never }) })} />);
    abrir();
    expect(screen.queryByText(/hardware declarado es diferente/i)).toBeNull();
    expect(screen.queryByText(/no hay información suficiente para acreditar/i)).toBeNull();
  });

  it('c1c_una_condicion_desconocida_no_desaparece_por_faltar_el_hardware_grabacion', () => {
    // Sin bloque de hardware declarado **pero** con condición efectiva desconocida: la
    // condición es un resultado de la comparación y se sigue explicando. Antes vivía dentro
    // de la rama que exige `hardware_grabacion`, así que este caso la hacía desaparecer.
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: null }) })}
        hardwareDeclarado="desconocido"
      />
    );
    abrir();

    // Se dice lo uno y lo otro, sin mezclarlos.
    expect(screen.getByText(/no hay información suficiente para acreditar/i)).toBeTruthy();
    expect(screen.getByText(/no traía datos del equipo/i)).toBeTruthy();
  });

  it('c1c_una_condicion_incompatible_no_desaparece_por_faltar_el_hardware_grabacion', () => {
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: null }) })}
        hardwareDeclarado="incompatible"
      />
    );
    abrir();

    expect(screen.getByText(/hardware declarado es diferente/i)).toBeTruthy();
  });

  it('c1c_el_kernel_distinto_sigue_sin_ser_incompatibilidad', () => {
    // El kernel es contexto de software: mismo equipo, otra versión del sistema. Rust dice
    // `compatible` y la tarjeta no añade nada por su cuenta.
    const otroKernel = {
      ...grabacionLocal,
      kernel: { valor: '6.12.1-arch1', procedencia: 'registrado_por_mangohud' },
    };
    render(
      <InstantaneaCard
        bench={bench({ snapshot: snapshot({ hardware_grabacion: otroKernel as never }) })}
        hardwareDeclarado="compatible"
      />
    );
    abrir();

    expect(screen.queryByText(/hardware declarado es diferente/i)).toBeNull();
    expect(screen.queryByText(/no hay información suficiente para acreditar/i)).toBeNull();
  });
});

/**
 * [6.4.D · UX-01] Distribución compacta del equipo.
 *
 * La tarjeta enseñaba cada etiqueta en un extremo y su valor en el otro, con toda la
 * sección entre medias. Lo que se acredita aquí es que la reorganización **no pierde ni
 * reinterpreta ningún dato**: se conservan todos los campos, las procedencias y la
 * separación entre lo grabado y lo detectado al analizar.
 */
describe('[6.4.D · UX-01] equipo compacto sin pérdida de datos', () => {
  const conGrabacion = () =>
    snapshot({
      hardware_grabacion: {
        gpu: { valor: 'AMD Radeon RX 6600 (RADV NAVI23)', procedencia: 'registrado_por_mangohud' },
        cpu: { valor: 'AMD Ryzen 5 5600X', procedencia: 'registrado_por_mangohud' },
        // MangoHud escribe la RAM en KiB; el GiB es la misma cifra convertida.
        ram_kib: { valor: 16777216, procedencia: 'registrado_por_mangohud' },
        ram_gib: { valor: 16, procedencia: 'registrado_por_mangohud' },
        kernel: { valor: '6.8.0-49-generic', procedencia: 'registrado_por_mangohud' },
        driver: null,
        os: { valor: 'Steam Runtime 3 (sniper)', procedencia: 'registrado_por_mangohud' },
        cpuscheduler: { valor: 'sched_ext', procedencia: 'registrado_por_mangohud' },
        intervalo_muestreo_ms: { valor: 100, procedencia: 'registrado_por_mangohud' },
      },
    });

  it('conserva todos los campos del equipo de la grabación', () => {
    render(<InstantaneaCard bench={bench({ snapshot: conGrabacion() })} />);
    abrir();

    for (const frag of [
      'AMD Radeon RX 6600 (RADV NAVI23)',
      'AMD Ryzen 5 5600X',
      '16 GiB', // la unidad se añade al pintar; el dato guardado es el número
      '6.8.0-49-generic',
      'Steam Runtime 3 (sniper)',
      'sched_ext',
    ]) {
      expect(screen.getByText(frag)).toBeTruthy();
    }
  });

  it('conserva todos los campos del equipo al analizar', () => {
    render(<InstantaneaCard bench={bench()} />);
    abrir();

    for (const frag of [
      'AMD Radeon RX 6800',
      'AMD Ryzen 7 5800X',
      '6.8.0',
      '24.0.9',
    ]) {
      expect(screen.getByText(frag)).toBeTruthy();
    }
  });

  it('no fusiona el equipo grabado con el detectado al analizar', () => {
    render(<InstantaneaCard bench={bench({ snapshot: conGrabacion() })} />);
    abrir();

    // Cada bloque conserva su propio título, y hay dos GPUs distintas en pantalla: una
    // por bloque. Se usa el encabezado de cada sección como referencia.
    expect(screen.getByText(/Equipo durante la grabación/)).toBeTruthy();
    expect(screen.getByText(/Equipo al analizar/)).toBeTruthy();
    expect(screen.getByText('AMD Radeon RX 6600 (RADV NAVI23)')).toBeTruthy();
    expect(screen.getByText('AMD Radeon RX 6800')).toBeTruthy();
  });

  it('una procedencia común se declara una sola vez en la cabecera', () => {
    render(<InstantaneaCard bench={bench({ snapshot: conGrabacion() })} />);
    abrir();

    // Todos los campos del bloque vienen de MangoHud: el distintivo aparece una vez.
    const distintivos = screen.getAllByText('Registrado por MangoHud');
    expect(distintivos).toHaveLength(1);
  });

  it('una procedencia distinta de la común se sigue diciendo en su fila', () => {
    const s = conGrabacion();
    // Un solo campo con otra procedencia rompe la uniformidad del bloque.
    s.hardware_grabacion!.gpu = {
      valor: 'GPU declarada a mano',
      procedencia: 'declarado_por_usuario',
    } as never;
    render(<InstantaneaCard bench={bench({ snapshot: s })} />);
    abrir();

    // La excepción no queda tapada por la procedencia común del bloque.
    expect(screen.getByText('Declarado por ti')).toBeTruthy();
  });

  it('un campo ausente sigue diciendo «No registrado», no se rellena con hoy', () => {
    render(<InstantaneaCard bench={bench({ snapshot: conGrabacion() })} />);
    abrir();
    // `driver` es null en el equipo grabado.
    expect(screen.getAllByText('No registrado').length).toBeGreaterThan(0);
  });

  it('el resumen de MangoHud conserva sus valores', () => {
    const s = snapshot({
      resumen_mangohud: {
        valores: [
          ['Average FPS', '61.4'],
          ['1% Min FPS', '48.2'],
          ['0.1% Min FPS', '39.7'],
          ['97% Percentile FPS', '58.1'],
        ],
        // Campos que el componente no usa para pintar: se declaran para tipar el fixture.
      } as never,
    });
    render(<InstantaneaCard bench={bench({ snapshot: s })} />);
    abrir();

    for (const v of ['61.4', '48.2', '39.7', '58.1']) {
      expect(screen.getByText(v)).toBeTruthy();
    }
  });
});
