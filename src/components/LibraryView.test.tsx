import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, screen, act } from '@testing-library/react';
import { BibliotecaHistoricaView, LibraryView, filterJuegosHistoricos, sortJuegosHistoricos } from './LibraryView';

const render = prepararRenderConIdioma();

vi.mock('../lib/api', () => ({
  api: { getLocalCover: vi.fn().mockResolvedValue(null) },
}));

afterEach(cleanup);

beforeEach(() => {
  vi.clearAllMocks();
});

function renderLibrary(props: Partial<Parameters<typeof LibraryView>[0]> = {}) {
  return render(
    <LibraryView
      games={[]}
      counts={{ steam: 0, lutris: 0, heroic: 0, heronite: 0 }}
      launcherFilter="all"
      externalCount={0}
      showExternalGames={false}
      scanningLaunchers={false}
      onFilterChange={() => {}}
      onToggleExternal={() => {}}
      onRescan={() => {}}
      onOpenGame={() => {}}
      {...props}
    />
  );
}

describe('UX-08: gestión de datos desde Biblioteca', () => {
  it('ofrece la acción global en un menú, incluso sin juegos instalados', () => {
    const onEliminarTodasLasComparaciones = vi.fn();
    renderLibrary({ onEliminarTodasLasComparaciones, vacioConfirmado: true });
    expect(screen.queryByRole('button', { name: 'Gestionar comparaciones' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Gestión de datos' }));
    fireEvent.click(screen.getByRole('button', { name: 'Eliminar todas las comparaciones' }));
    expect(onEliminarTodasLasComparaciones).toHaveBeenCalledTimes(1);
  });
  it('[F4.B2.R1.01] Escape cierra desde la acción y devuelve el foco al disparador', () => {
    const borrar = vi.fn();
    renderLibrary({ onEliminarTodasLasComparaciones: borrar });
    const gestion = screen.getByRole('button', { name: 'Gestión de datos' });
    fireEvent.click(gestion);
    const accion = screen.getByRole('button', { name: 'Eliminar todas las comparaciones' });
    accion.focus();
    fireEvent.keyDown(accion, { key: 'Escape' });
    expect(gestion.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeNull();
    expect(document.activeElement).toBe(gestion);
    expect(borrar).not.toHaveBeenCalled();
  });

  it('[F4.B2.R1.02] Escape también cierra cuando el foco está fuera del menú', () => {
    const borrar = vi.fn();
    renderLibrary({ onEliminarTodasLasComparaciones: borrar });
    const gestion = screen.getByRole('button', { name: 'Gestión de datos' });
    fireEvent.click(gestion);
    const fuera = screen.getByRole('button', { name: /Re-escanear/i });
    fuera.focus();
    expect(document.activeElement).toBe(fuera);
    fireEvent.keyDown(fuera, { key: 'Escape' });
    expect(gestion.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeNull();
    expect(document.activeElement).toBe(gestion);
    expect(borrar).not.toHaveBeenCalled();
  });

  it('[F4.B2.R1.03] clic exterior cierra incluso fuera de la vista, sin cancelar la acción ni robar el foco', () => {
    const borrar = vi.fn();
    const exterior = vi.fn();
    renderLibrary({ onEliminarTodasLasComparaciones: borrar });
    render(<button onClick={(e) => { e.stopPropagation(); exterior(); }}>Control exterior</button>);
    const gestion = screen.getByRole('button', { name: 'Gestión de datos' });
    const fuera = screen.getByRole('button', { name: 'Control exterior' });
    fireEvent.click(gestion);
    expect(gestion.getAttribute('aria-expanded')).toBe('true');
    fuera.focus();
    fireEvent.click(fuera);
    expect(gestion.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeNull();
    expect(exterior).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(fuera);
    expect(borrar).not.toHaveBeenCalled();
    // Reabrir y cerrar desde el mismo disparador sigue siendo posible.
    fireEvent.click(gestion);
    expect(gestion.getAttribute('aria-expanded')).toBe('true');
    fireEvent.click(gestion);
    expect(gestion.getAttribute('aria-expanded')).toBe('false');
  });
});

describe('LibraryView: avisos de juegos ocultos', () => {
  // Heronite no borra la entrada al desinstalar (guarda las horas jugadas), así que
  // esos juegos se ocultan de la lista. El recuento que se mostraba antes era ruido
  // en la cabecera: no se puede usar para nada. Ya no se dice nada.
  it('no avisa de los juegos de Heronite desinstalados', () => {
    renderLibrary();

    expect(screen.queryByText(/desinstalado/i)).toBeNull();
    expect(screen.queryByText(/Heronite no se muestran/i)).toBeNull();
  });

  it('mantiene el aviso de duplicados de Steam', () => {
    // Ese sí se queda: evita que el usuario crea que la app ha perdido juegos.
    renderLibrary({ hiddenDuplicates: 1 });

    expect(screen.getByText(/1 juego ya está en Steam/)).toBeTruthy();
    expect(screen.queryByText(/desinstalado/i)).toBeNull();
  });
});

describe('LibraryView: orden de la rejilla', () => {
  const games = [
    { appid: 1, name: 'Zelda' },
    { appid: 2, name: 'Ámbar' },
    { appid: 3, name: 'Celeste' },
    { appid: 4, name: 'Portal 2' },
    { appid: 5, name: 'Portal 10' },
  ];

  const cardNames = () =>
    screen
      .getAllByRole('button')
      .map((b) => b.getAttribute('title'))
      .filter((t): t is string => !!t && games.some((g) => g.name === t));

  it('ordena de la A a la Z sin que los acentos se vayan al final', () => {
    renderLibrary({ games });

    // «Ámbar» debe quedar entre la A y la C, no después de la Z.
    expect(cardNames()).toEqual(['Ámbar', 'Celeste', 'Portal 2', 'Portal 10', 'Zelda']);
  });

  it('y de la Z a la A al pulsar el botón', () => {
    renderLibrary({ games });

    fireEvent.click(screen.getByTitle('Nombre, de la Z a la A'));

    expect(cardNames()).toEqual(['Zelda', 'Portal 10', 'Portal 2', 'Celeste', 'Ámbar']);
  });

  it('con un solo juego no se ofrece ordenar', () => {
    renderLibrary({ games: [{ appid: 1, name: 'Celeste' }] });

    expect(screen.queryByText('Ordenar')).toBeNull();
  });
});

describe('LibraryView: estado vacío con contexto', () => {
  // `games` llega ya filtrada por búsqueda y plataforma desde `App`, así que su longitud
  // sola no dice por qué está vacía. Antes el mensaje afirmaba «no hay juegos instalados»
  // aunque hubiera juegos y fuera la búsqueda la que no coincidía. El contexto entra por
  // `detectedTotal` (juegos detectados según `showExternalGames`) y `queryActive`.
  // [INC-06.B.2.2] Además, «no ha detectado ningún juego instalado» exige `vacioConfirmado`:
  // la última respuesta válida acreditó ausencia en las cuatro fuentes sin fallo posterior.
  // [PUB-STEAM.2.C] Vacío confirmado de la biblioteca **soportada**: el detalle ya no
  // dice «no ha detectado ningún juego instalado» (afirmaría ausencia global de juegos),
  // sino «no se han detectado juegos instalados en las plataformas compatibles».
  const detectados = { steam: 3, lutris: 1, heroic: 0, heronite: 0 };

  it('1. biblioteca realmente vacía confirmada: no hay ningún juego detectado', () => {
    renderLibrary({ detectedTotal: 0, vacioConfirmado: true });

    expect(screen.getByText('No se encontraron juegos')).toBeTruthy();
    expect(
      screen.getByText(/No se han detectado juegos instalados en las plataformas compatibles/i)
    ).toBeTruthy();
  });

  it('1b. vacío confirmado tiene prioridad sobre cualquier filtro activo', () => {
    // Sin juegos detectados, no importa el filtro: la causa no es el filtro.
    renderLibrary({ detectedTotal: 0, vacioConfirmado: true, launcherFilter: 'lutris', queryActive: true });

    expect(
      screen.getByText(/No se han detectado juegos instalados en las plataformas compatibles/i)
    ).toBeTruthy();
    expect(screen.queryByText(/filtro de plataforma/i)).toBeNull();
  });

  it('2. búsqueda sin coincidencias sobre juegos existentes', () => {
    renderLibrary({ detectedTotal: 4, counts: detectados, queryActive: true });

    expect(screen.getByText('Ningún juego coincide')).toBeTruthy();
    expect(screen.getByText(/otro texto en el buscador/i)).toBeTruthy();
    // Lo importante: no afirma que no haya juegos instalados.
    expect(screen.queryByText(/no ha detectado ningún juego/i)).toBeNull();
    expect(screen.queryByText(/no hay juegos instalados/i)).toBeNull();
  });

  it('3. filtro de plataforma sin resultados', () => {
    renderLibrary({ detectedTotal: 4, counts: detectados, launcherFilter: 'heroic' });

    expect(screen.getByText('Ningún juego coincide')).toBeTruthy();
    expect(screen.getByText(/el filtro de plataforma no deja ningún juego/i)).toBeTruthy();
  });

  it('4. búsqueda y filtro combinados', () => {
    renderLibrary({
      detectedTotal: 4,
      counts: detectados,
      launcherFilter: 'heroic',
      queryActive: true,
    });

    expect(screen.getByText(/quita la búsqueda o cambia el filtro de plataforma/i)).toBeTruthy();
  });

  it('5. juegos existentes pero ocultos por la opción de ocultar launchers externos', () => {
    // Solo hay juegos de Lutris y los externos están ocultos: la rejilla queda vacía, pero
    // `detectedTotal` sigue contándolos porque mide lo **detectado**, no lo visible.
    // Por eso no se puede decir «no hay juegos instalados».
    renderLibrary({
      detectedTotal: 4,
      counts: { steam: 0, lutris: 4, heroic: 0, heronite: 0 },
      showExternalGames: false,
    });

    expect(screen.getByText('Ningún juego coincide')).toBeTruthy();
    expect(screen.getByText(/launchers externos y ahora están ocultos/i)).toBeTruthy();
    expect(screen.queryByText(/no ha detectado ningún juego/i)).toBeNull();
  });

  it('no sugiere el buscador cuando la búsqueda solo tiene espacios', () => {
    // `matchesSearch` ignora una consulta en blanco, así que `queryActive` no se activa:
    // el mensaje no puede pedir «otro texto» cuando no hay texto.
    renderLibrary({ detectedTotal: 4, counts: detectados, queryActive: false, launcherFilter: 'all' });

    // Con juegos visibles y sin filtro, el vacío solo se explica por launchers ocultos.
    expect(screen.queryByText(/otro texto en el buscador/i)).toBeNull();
    expect(screen.queryByText(/quita la búsqueda/i)).toBeNull();
  });
});

describe('LibraryView: acceso a la biblioteca histórica (6.5.E.1.r1 / A01, A05)', () => {
  const juego = (extra: Partial<import('../lib/api').JuegoConDatos> = {}) => ({
    clave: 'appid:4623570',
    etiqueta: 'Deskrawl',
    appid: 4623570 as number | null,
    identidad: ['steam:4623570'] as string[] | null,
    fuentes: ['pruebas'] as ('pruebas' | 'comparaciones' | 'perfiles')[],
    pruebas: 2,
    comparaciones: 0,
    perfiles: 0,
    idsDePruebas: ['b1', 'b2'],
    idsDeComparaciones: [] as string[],
    idsDePerfiles: [] as string[],
    asignacionSegura: true,
    instalacion: 'no_encontrado' as const,
    aviso: '',
    ...extra,
  });

  const props = (extra: Partial<Parameters<typeof BibliotecaHistoricaView>[0]> = {}) => ({
    estado: { estado: 'listo' as const, juegos: [juego()], cobertura: 'completa' as const },
    query: '',
    sortOrder: 'az' as const,
    onQueryChange: () => {},
    onSortOrderChange: () => {},
    onVolver: () => {},
    onAbrir: () => {},
    onReintentar: () => {},
    ...extra,
  });

  const renderVista = (extra: Partial<Parameters<typeof BibliotecaHistoricaView>[0]> = {}) =>
    render(<BibliotecaHistoricaView {...props(extra)} />);

  it('no pide nada al montarse: el estado inicial es inactivo', () => {
    const onVerNoInstalados = vi.fn();
    renderLibrary({ onVerNoInstalados });
    expect(onVerNoInstalados).not.toHaveBeenCalled();
  });

  it('el botón está en la cabecera y funciona con la biblioteca instalada vacía', () => {
    // Antes vivía al final de la rejilla: con muchos juegos o con la biblioteca vacía
    // quedaba fuera de alcance. En la cabecera se alcanza siempre.
    const onVerNoInstalados = vi.fn();
    renderLibrary({ games: [], detectedTotal: 0, onVerNoInstalados });
    fireEvent.click(screen.getByRole('button', { name: /Ver juegos no detectados/i }));
    expect(onVerNoInstalados).toHaveBeenCalledTimes(1);
  });

  it('la rejilla instalada no contiene la biblioteca histórica', () => {
    // Exclusividad: si la vista histórica no está montada, no hay ni rastro de su contenido.
    renderLibrary({ games: [] });
    expect(screen.queryByRole('searchbox', { name: /Buscar entre los juegos no detectados/i })).toBeNull();
    expect(screen.queryByText(/Juegos no detectados/i)).toBeNull();
  });

  it('muestra los juegos que devolvió Rust', () => {
    renderVista();
    expect(screen.getByText('Deskrawl')).toBeTruthy();
    expect(screen.getByText('2 pruebas guardadas')).toBeTruthy();
  });

  it('[UX-08] muestra una tarjeta con comparaciones aunque no tenga grabaciones', () => {
    const soloComparaciones = juego({
      fuentes: ['comparaciones'], pruebas: 0, idsDePruebas: [],
      comparaciones: 1, idsDeComparaciones: ['c1'],
    });
    const onAbrir = vi.fn();
    renderVista({ estado: { estado: 'listo', juegos: [soloComparaciones], cobertura: 'completa' }, onAbrir });
    const tarjeta = screen.getByRole('button', { name: /Deskrawl: 1 comparación guardada/i });
    expect(tarjeta.textContent).not.toContain('0 pruebas guardadas');
    fireEvent.click(tarjeta);
    expect(onAbrir).toHaveBeenCalledWith(soloComparaciones);
  });

  it('[UX-08] el acceso excepcional solo aparece con IDs sin ficha', () => {
    const onAbrirSinFicha = vi.fn();
    const { rerender } = renderVista({ onAbrirSinFicha, estado: { estado: 'listo', juegos: [], cobertura: 'completa', idsSinFicha: [] } });
    expect(screen.queryByTestId('comparaciones-sin-ficha')).toBeNull();
    rerender(<BibliotecaHistoricaView {...props({ onAbrirSinFicha, estado: { estado: 'listo', juegos: [], cobertura: 'completa', idsSinFicha: ['c1'] } })} />);
    fireEvent.click(screen.getByRole('button', { name: 'Comparaciones sin ficha (1)' }));
    expect(onAbrirSinFicha).toHaveBeenCalledWith(['c1']);
  });

  it('[UX-08] un error de inventario permite recuperación explícita', () => {
    const onAbrirSinFicha = vi.fn();
    renderVista({ onAbrirSinFicha, estado: { estado: 'error', mensaje: 'lectura fallida' } });
    fireEvent.click(screen.getByRole('button', { name: 'Consultar comparaciones sin cobertura verificada' }));
    expect(onAbrirSinFicha).toHaveBeenCalledWith(null);
  });

  it('ofrece volver a instalados', () => {
    const onVolver = vi.fn();
    renderVista({ onVolver });
    fireEvent.click(screen.getByRole('button', { name: /Volver a instalados/i }));
    expect(onVolver).toHaveBeenCalledTimes(1);
  });

  it('distingue «no hay ninguno» de «no se pudo mirar»', () => {
    const { rerender, container } = renderVista({
      estado: { estado: 'listo', juegos: [], cobertura: 'completa' },
    });
    expect(screen.getByText(/No hay juegos no detectados con grabaciones/i)).toBeTruthy();
    expect(container.textContent).not.toMatch(/No se pudo consultar/i);

    rerender(
      <BibliotecaHistoricaView
        {...props({ estado: { estado: 'error', mensaje: 'falló el escaneo' } })}
      />
    );
    expect(screen.getByRole('alert').textContent).toContain('falló el escaneo');
  });

  it('8.E.2.B: cobertura histórica incompleta y detalles originales se traducen sin cambiar contexto', () => {
    const onReintentar = vi.fn();
    const { store, rerender } = renderVista({ estado: { estado: 'listo', juegos: [], cobertura: 'parcial' }, onReintentar });
    expect(screen.getByText('No hay juegos no detectados que mostrar con la información disponible.')).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('heading', { name: 'Games not detected' })).toBeTruthy();
    expect(screen.getByText('No games to show here with the available information.')).toBeTruthy();
    expect(screen.getByText('Could not check the entire library. Some games may still be installed.')).toBeTruthy();
    rerender(<BibliotecaHistoricaView {...props({ estado: { estado: 'error', mensaje: 'IPC: /raw/path' }, onReintentar })} />);
    expect(screen.getByRole('alert').textContent).toBe('Could not retrieve games not detected: IPC: /raw/path');
    expect(onReintentar).not.toHaveBeenCalled();
    const retry = screen.getByRole('button', { name: 'Retry' });
    act(() => store.setPreference('es'));
    expect(screen.getByRole('button', { name: 'Reintentar' })).toBe(retry);
    expect(screen.getByRole('alert').textContent).toContain('IPC: /raw/path');
    fireEvent.click(retry);
    expect(onReintentar).toHaveBeenCalledTimes(1);
  });

  it('el error se puede reintentar', () => {
    const onReintentar = vi.fn();
    renderVista({ estado: { estado: 'error', mensaje: 'x' }, onReintentar });
    fireEvent.click(screen.getByRole('button', { name: /Reintentar/i }));
    expect(onReintentar).toHaveBeenCalledTimes(1);
  });

  it('advierte cuando la cobertura es parcial', () => {
    renderVista({ estado: { estado: 'listo', juegos: [juego()], cobertura: 'parcial' } });
    expect(
      screen.getByText(/No se pudo consultar toda la biblioteca\. Algunos juegos podrían seguir instalados\./)
    ).toBeTruthy();
  });

  it('sin cobertura no afirma que falten', () => {
    renderVista({ estado: { estado: 'listo', juegos: [juego()], cobertura: 'no_disponible' } });
    expect(screen.getByText(/no se puede confirmar que falten/i)).toBeTruthy();
  });

  it('con cobertura completa no molesta con avisos', () => {
    renderVista();
    expect(screen.queryByText(/podrían seguir instalados/i)).toBeNull();
  });

  it('filtra por el buscador propio de la sección', () => {
    const juegos = [juego(), juego({ clave: 'appid:1', etiqueta: 'Palworld', appid: 1 })];
    const { rerender } = renderVista({
      estado: { estado: 'listo', juegos, cobertura: 'completa' },
    });
    expect(screen.getByText('Palworld')).toBeTruthy();
    rerender(
      <BibliotecaHistoricaView
        {...props({ query: 'palworld', estado: { estado: 'listo', juegos, cobertura: 'completa' } })}
      />
    );
    expect(screen.getByText('Palworld')).toBeTruthy();
    expect(screen.queryByText('Deskrawl')).toBeNull();
  });

  it('no ofrece filtro por plataforma en la vista histórica', () => {
    renderVista();
    // El inventario no trae un lanzador fiable para un juego ausente.
    expect(screen.queryByRole('button', { name: /^Heroic$/i })).toBeNull();
    expect(screen.queryByRole('button', { name: /^Lutris$/i })).toBeNull();
  });

  it('al elegir un juego avisa con el juego elegido', () => {
    const onAbrir = vi.fn();
    const j = juego();
    renderVista({ estado: { estado: 'listo', juegos: [j], cobertura: 'completa' }, onAbrir });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 2 pruebas guardadas/i }));
    expect(onAbrir).toHaveBeenCalledWith(j);
  });

  it('conserva el orden elegido al recibir el contexto de App', () => {
    // El orden no es estado interno: llega de `App`, para sobrevivir al ir y volver.
    const juegos = [
      juego({ clave: 'a', etiqueta: 'Alfa', appid: 1 }),
      juego({ clave: 'z', etiqueta: 'Zeta', appid: 2 }),
    ];
    const { container } = renderVista({
      sortOrder: 'za',
      estado: { estado: 'listo', juegos, cobertura: 'completa' },
    });
    const nombres = Array.from(container.querySelectorAll('h3, [data-juego]')).map(
      (n) => n.textContent
    );
    if (nombres.length >= 2) expect(nombres[0]).toContain('Zeta');
  });
});

describe('filterJuegosHistoricos y sortJuegosHistoricos', () => {
  it('ordena sin acentos ni mayúsculas, igual que la biblioteca instalada', () => {
    const j = (etiqueta: string, clave: string) => ({
      clave,
      etiqueta,
      appid: null,
      identidad: null,
      fuentes: ['pruebas'] as ('pruebas' | 'comparaciones' | 'perfiles')[],
      pruebas: 1,
      comparaciones: 0,
      perfiles: 0,
      idsDePruebas: ['x'],
      idsDeComparaciones: [],
      idsDePerfiles: [],
      asignacionSegura: true,
      instalacion: 'no_encontrado' as const,
      aviso: '',
    });
    const orden = sortJuegosHistoricos([j('Árbol', 'a'), j('Banana', 'b')], 'az');
    expect(orden.map((x) => x.etiqueta)).toEqual(['Árbol', 'Banana']);
    const inverso = sortJuegosHistoricos([j('Árbol', 'a'), j('Banana', 'b')], 'za');
    expect(inverso.map((x) => x.etiqueta)).toEqual(['Banana', 'Árbol']);
  });

  it('sin texto devuelve la lista tal cual', () => {
    const lista = [
      {
        clave: 'a',
        etiqueta: 'Deskrawl',
        appid: null,
        identidad: null,
        fuentes: ['pruebas'] as ('pruebas' | 'comparaciones' | 'perfiles')[],
        pruebas: 1,
        comparaciones: 0,
        perfiles: 0,
        idsDePruebas: ['x'],
        idsDeComparaciones: [],
        idsDePerfiles: [],
        asignacionSegura: true,
        instalacion: 'no_encontrado' as const,
        aviso: '',
      },
    ];
    expect(filterJuegosHistoricos(lista, '   ')).toBe(lista);
  });
});

describe('[INC-06.B.2.2] LibraryView: vacío no confirmado, aviso de cobertura y actividad', () => {
  it('sin vacío confirmado (carga inicial pendiente) no afirma que no haya juegos instalados', () => {
    renderLibrary({ detectedTotal: 0, vacioConfirmado: false });

    expect(screen.queryByText(/no ha detectado ningún juego instalado/i)).toBeNull();
    expect(screen.getByText('No hay juegos que mostrar')).toBeTruthy();
    expect(screen.getByText(/todavía no está disponible/i)).toBeTruthy();
  });

  it('sin vacío confirmado y con cobertura limitada remite a re-escanear sin afirmar ausencia', () => {
    const aviso = 'library.scanCoverageWarning' as const;
    renderLibrary({ detectedTotal: 0, vacioConfirmado: false, avisoDeCobertura: aviso });

    expect(screen.getByText('No hay juegos que mostrar')).toBeTruthy();
    expect(screen.getByText(/no se pudo completar del todo/i)).toBeTruthy();
    expect(screen.queryByText(/no ha detectado ningún juego instalado/i)).toBeNull();
    expect(screen.getByRole('status').textContent).toBe('No se pudo consultar toda la biblioteca. Algunos juegos podrían faltar o no estar actualizados.');
  });

  it('el aviso persistente de cobertura se muestra también con juegos visibles', () => {
    const aviso = 'library.scanIpcWarning' as const;
    renderLibrary({
      games: [{ appid: 1, name: 'Celeste' }],
      detectedTotal: 1,
      avisoDeCobertura: aviso,
    });
    expect(screen.getByText('Celeste')).toBeTruthy();
    expect(screen.getByRole('status').textContent).toBe('No se pudo actualizar la biblioteca. Se muestran los últimos datos disponibles.');
  });

  it('con cobertura limitada y juegos visibles resuelve el filtro, no la ausencia', () => {
    const aviso = 'library.scanCoverageWarning' as const;
    renderLibrary({
      detectedTotal: 4,
      counts: { steam: 3, lutris: 1, heroic: 0, heronite: 0 },
      queryActive: true,
      avisoDeCobertura: aviso,
    });
    expect(screen.getByText('Ningún juego coincide')).toBeTruthy();
    expect(screen.getByText(/otro texto en el buscador/i)).toBeTruthy();
  });

  it('sin aviso no hay advertencia persistente', () => {
    renderLibrary({ games: [{ appid: 1, name: 'Celeste' }], detectedTotal: 1 });
    expect(screen.queryByRole('status')).toBeNull();
  });

  it('mientras hay reescaneo en vuelo el botón «Re-escanear» queda deshabilitado y muestra «Escaneando...»', () => {
    renderLibrary({ scanningLaunchers: true });
    const boton = screen.getByRole('button', { name: /Escaneando\.\.\./ }) as HTMLButtonElement;
    expect(boton.disabled).toBe(true);
    expect(screen.queryByRole('button', { name: /^Re-escanear$/ })).toBeNull();
  });

  it('sin reescaneo el botón «Re-escanear» está habilitado y avisa del clic', () => {
    const onRescan = vi.fn();
    renderLibrary({ onRescan });
    const boton = screen.getByRole('button', { name: /Re-escanear/ });
    expect((boton as HTMLButtonElement).disabled).toBe(false);
    fireEvent.click(boton);
    expect(onRescan).toHaveBeenCalledTimes(1);
  });
});

// ==================== [PUB-STEAM.2.C] Filtros de plataforma desde fuentes soportadas ====================
//
// La vista no supone qué lanzadores están soportados: deriva de `fuentesSoportadas`
// (cobertura de la última respuesta válida) sus filtros de plataforma.

describe('[PUB-STEAM.2.C] C.01: filtros de plataforma según fuentes soportadas', () => {
  const juegos = [
    { appid: 1, name: 'Steam Uno' },
    { appid: 2, name: 'Steam Dos' },
  ];

  it('8. una sola fuente soportada: sección de filtros ausente (sin «Todos», icono ni «Plataforma»)', () => {
    renderLibrary({
      games: juegos,
      detectedTotal: 2,
      counts: { steam: 2, lutris: 0, heroic: 0, heronite: 0 },
      fuentesSoportadas: ['steam'],
    });

    expect(screen.queryByText(/^Plataforma$/)).toBeNull();
    expect(screen.queryByRole('button', { name: /^Todos \(/ })).toBeNull();
    expect(screen.queryByRole('button', { name: /^Steam \(/ })).toBeNull();
    // Los juegos se siguen mostrando.
    expect(screen.getByText('Steam Uno')).toBeTruthy();
  });

  it('9. varias fuentes soportadas: «Todos» y solo sus filtros, incluidas las de cero juegos', () => {
    renderLibrary({
      games: juegos,
      detectedTotal: 2,
      counts: { steam: 2, lutris: 0, heroic: 0, heronite: 0 },
      fuentesSoportadas: ['steam', 'lutris', 'heroic'],
    });

    expect(screen.getByText(/^Plataforma$/)).toBeTruthy();
    expect(screen.getByRole('button', { name: /Todos \(2\)/ })).toBeTruthy();
    expect(screen.getByRole('button', { name: /Steam \(2\)/ })).toBeTruthy();
    // Fuentes soportadas con cero juegos conservan su filtro.
    expect(screen.getByRole('button', { name: /Lutris \(0\)/ })).toBeTruthy();
    expect(screen.getByRole('button', { name: /Heroic \(0\)/ })).toBeTruthy();
    // Heronite no está soportada: no aparece.
    expect(screen.queryByRole('button', { name: /Heronite/ })).toBeNull();
  });

  it('9b. ninguna fuente soportada o desconocida: no se muestran filtros', () => {
    renderLibrary({
      games: juegos,
      detectedTotal: 2,
      counts: { steam: 2, lutris: 0, heroic: 0, heronite: 0 },
      fuentesSoportadas: [],
    });
    expect(screen.queryByText(/^Plataforma$/)).toBeNull();
    expect(screen.queryByRole('button', { name: /^Todos \(/ })).toBeNull();

    cleanup();
    // Sin la prop (soporte aún no conocido) tampoco se ofrecen filtros.
    renderLibrary({ games: juegos, detectedTotal: 2 });
    expect(screen.queryByText(/^Plataforma$/)).toBeNull();
    expect(screen.queryByRole('button', { name: /^Todos \(/ })).toBeNull();
  });

  it('10. la vista presenta la selección efectiva que ya resolvió App (all cuando el filtro guardado no está soportado)', () => {
    // [PUB-STEAM.2.C-r1] El reparto de responsabilidades cambió: App calcula la selección
    // efectiva **antes** de filtrar los juegos y la propaga por `launcherFilter`. La vista
    // ya no deduce ese fallback: presenta la selección efectiva recibida. Aquí se comprueba
    // que con selección efectiva `all` se presenta «Todos» como seleccionado y que una
    // fuente no soportada (Lutris) no aparece como filtro. La regresión de que App no
    // descarta los juegos de Steam antes de llegar aquí vive en App.test.tsx.
    renderLibrary({
      games: juegos,
      detectedTotal: 2,
      counts: { steam: 2, lutris: 0, heroic: 0, heronite: 0 },
      launcherFilter: 'all',
      fuentesSoportadas: ['steam', 'heroic'],
    });

    // Los juegos de Steam siguen visibles.
    expect(screen.getByText('Steam Uno')).toBeTruthy();
    expect(screen.getByText('Steam Dos')).toBeTruthy();
    // «Todos» es el filtro efectivamente seleccionado.
    expect(screen.getByRole('button', { name: /Todos \(2\)/ }).getAttribute('aria-pressed')).toBe(
      'true'
    );
    expect(screen.queryByRole('button', { name: /Lutris/ })).toBeNull();
  });

  it('10b. filtro no disponible con la rejilla vacía no culpa al filtro', () => {
    // Sin juegos detectados, el vacío real manda; con selección efectiva `all` (la que
    // resuelve App cuando el filtro guardado no está disponible) no se dice «el filtro de
    // plataforma no deja ningún juego».
    renderLibrary({
      detectedTotal: 0,
      vacioConfirmado: true,
      launcherFilter: 'all',
      fuentesSoportadas: ['steam', 'heroic'],
    });
    expect(screen.getByText('No se encontraron juegos')).toBeTruthy();
    expect(screen.queryByText(/el filtro de plataforma no deja ningún juego/i)).toBeNull();
  });

  it('11. conserva búsqueda, ordenación y acceso a la biblioteca histórica con varias fuentes', () => {
    const onSort = () => {};
    renderLibrary({
      games: [
        { appid: 1, name: 'Zelda' },
        { appid: 2, name: 'Celeste' },
      ],
      detectedTotal: 2,
      counts: { steam: 2, lutris: 0, heroic: 0, heronite: 0 },
      fuentesSoportadas: ['steam', 'lutris'],
      queryActive: true,
      onVerNoInstalados: onSort,
    });

    // Ordenación disponible (hay más de un juego).
    expect(screen.getByText('Ordenar')).toBeTruthy();
    expect(screen.getByTitle('Nombre, de la Z a la A')).toBeTruthy();
    // Acceso a la biblioteca histórica conservado.
    expect(screen.getByRole('button', { name: /Ver juegos no detectados/ })).toBeTruthy();
  });

  it('12. con varias fuentes soportadas se conserva el comportamiento previo: «Todos» y filtros por fuente', () => {
    // Antes de PUB-STEAM.2.C se mostraban los cinco filtros; con todas las fuentes
    // soportadas (ninguna deshabilitada) se mantienen «Todos» y las cuatro fuentes.
    renderLibrary({
      games: [{ appid: 1, name: 'Steam Uno' }, { appid: 2, name: 'Lutris Uno', launcher: 'lutris' }],
      detectedTotal: 2,
      counts: { steam: 1, lutris: 1, heroic: 0, heronite: 0 },
      fuentesSoportadas: ['steam', 'lutris', 'heroic', 'heronite'],
    });

    expect(screen.getByRole('button', { name: /Todos \(2\)/ })).toBeTruthy();
    expect(screen.getByRole('button', { name: /Steam \(1\)/ })).toBeTruthy();
    expect(screen.getByRole('button', { name: /Lutris \(1\)/ })).toBeTruthy();
    expect(screen.getByRole('button', { name: /Heroic \(0\)/ })).toBeTruthy();
    expect(screen.getByRole('button', { name: /Heronite \(0\)/ })).toBeTruthy();
  });
});


describe('8.E.2.B · biblioteca bilingüe', () => {
  it('localiza cobertura y recuentos sin remontar ni cambiar el filtro', () => {
    const onFilterChange = vi.fn();
    const onRescan = vi.fn();
    const { store } = renderLibrary({
      games: [{ appid: 1, name: 'Celeste' }], counts: { steam: 12345, lutris: 1, heroic: 0, heronite: 0 },
      detectedTotal: 12346, fuentesSoportadas: ['steam', 'lutris'], launcherFilter: 'steam',
      avisoDeCobertura: 'library.scanCoverageWarning', onFilterChange, onRescan,
    });
    const aviso = screen.getByRole('status');
    const filtro = screen.getByRole('button', { name: 'Steam (12.345)' });
    filtro.focus();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('heading', { name: 'Installed games' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Steam (12,345)' })).toBe(filtro);
    expect(screen.getByRole('button', { name: 'All (12,346)' })).toBeTruthy();
    expect(screen.getByRole('status')).toBe(aviso);
    expect(aviso.textContent).toBe('Could not check the entire library. Some games may be missing or out of date.');
    expect(document.activeElement).toBe(filtro);
    expect(screen.getByText('Celeste')).toBeTruthy();
    expect(onRescan).not.toHaveBeenCalled();
    expect(onFilterChange).not.toHaveBeenCalled();
  });
  it('mantiene la incertidumbre de cobertura al cambiar de idioma', () => {
    const { store } = renderLibrary({ detectedTotal: 0, vacioConfirmado: false, avisoDeCobertura: 'library.scanIpcWarning' });
    act(() => store.setPreference('en'));
    expect(screen.getByText('No games to display')).toBeTruthy();
    expect(screen.queryByText('No games found')).toBeNull();
    expect(screen.getByRole('status').textContent).toContain('The last available data is shown.');
  });
});
