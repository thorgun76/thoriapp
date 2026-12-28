import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { PerfilesTab } from './PerfilesTab';
import type { Profile } from '../lib/types';
import { api } from '../lib/api';
import { clearCoverCache } from '../hooks/useLocalCover';

beforeEach(() => {
  clearCoverCache();
  // Las pruebas de gestión no necesitan esperar una lectura de carátula. Las pruebas
  // de imágenes resuelven explícitamente la petición y recorren el hook real.
  vi.spyOn(api, 'getLocalCover').mockReturnValue(new Promise(() => {}));
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const perfil = (over: Partial<Profile> = {}): Profile => ({
  id: 'p1',
  name: 'Rendimiento',
  appid: 1623730,
  game_name: 'Palworld',
  enabled_params: [true],
  selected_community_recs: [],
  selected_engine_recs: [],
  force_proton: true,
  expert_mode: false,
  use_manual_command: false,
  command: 'DXVK_HUD=1 %command%',
  created_at: '2024-01-01T00:00:00Z',
  updated_at: '2024-01-01T00:00:00Z',
  ...over,
});

const props = (over: Partial<Parameters<typeof PerfilesTab>[0]> = {}) => ({
  profiles: [perfil()],
  // Comando por **posición**, igual que las claves.
  profileCommands: ['DXVK_HUD=1 %command%'],
  onCopy: vi.fn(),
  onExport: vi.fn(),
  onDelete: vi.fn(),
  onImportar: vi.fn(),
  onExportarTodos: vi.fn(),
  // Identidad por **posición**, no indexada por id.
  claves: ['steam:1623730'],
  identidades: [{ tipo: 'steam', appid: 1623730 } as const],
  ...over,
});

describe('PerfilesTab', () => {
  it('sin perfiles explica el estado vacío en vez de una lista en blanco', () => {
    render(<PerfilesTab {...props({ profiles: [], claves: [], identidades: [] })} />);
    expect(screen.getByText('No tienes perfiles guardados')).toBeTruthy();
  });

  // F23: desde la biblioteca no se abre ni se carga un perfil. No se sabe si hay cambios
  // sin guardar en la configuración actual, así que esas acciones viven en la ficha del
  // juego y aquí **no** deben existir, ni siquiera como botón deshabilitado.
  it('no ofrece «Abrir juego» ni «Cargar en el juego»', () => {
    render(<PerfilesTab {...props()} />);

    // Desplegar el grupo para que se rendericen las acciones de sus perfiles.
    fireEvent.click(screen.getByText('Palworld'));

    expect(screen.queryByText('Abrir juego')).toBeNull();
    expect(screen.queryByText('Cargar en el juego')).toBeNull();
    // Las acciones que sí se conservan.
    expect(screen.getByText('Exportar')).toBeTruthy();
    expect(screen.getByText('Eliminar')).toBeTruthy();
  });

  // La agrupación es por la identidad que calcula Rust: dos juegos distintos son dos grupos
  // distintos, aunque uno no esté desplegado.
  it('agrupa por juego y muestra el número de perfiles', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [
            perfil(),
            perfil({ id: 'p2', name: 'Calidad', appid: 251570, game_name: '7 Days to Die' }),
          ],
          claves: ['steam:1623730', 'steam:251570'],
          identidades: [
            { tipo: 'steam', appid: 1623730 } as const,
            { tipo: 'steam', appid: 251570 } as const,
          ],
        })}
      />
    );

    // Los dos grupos se anuncian por el nombre del juego, con 1 perfil cada uno.
    expect(screen.getByText('Palworld')).toBeTruthy();
    expect(screen.getByText('7 Days to Die')).toBeTruthy();
    // F33: la línea del grupo lleva el lanzador acreditado, no solo el recuento.
    expect(screen.getAllByText('Steam · 1 perfil guardado')).toHaveLength(2);

    // Un perfil concreto solo aparece al desplegar su grupo.
    expect(screen.queryByText('Rendimiento')).toBeNull();
    fireEvent.click(screen.getByText('Palworld'));
    expect(screen.getByText('Rendimiento')).toBeTruthy();
  });

  // Históricos: los que no tienen identidad acreditada van a su propio grupo, no se
  // mezclan con un juego ni se presentan como si supiéramos a qué pertenecen.
  it('separa los perfiles sin asociación', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [perfil({ id: 'h1', name: 'Viejo', game_name: 'Antiguo' })],
          claves: [null],
          identidades: [null],
        })}
      />
    );

    expect(screen.getByText('Perfiles sin asociación')).toBeTruthy();
    // «Sin asociación» no ofrece borrado colectivo.
    expect(screen.queryByLabelText(/Acciones de/)).toBeNull();
    fireEvent.click(screen.getByText('Perfiles sin asociación'));
    expect(screen.getByText('Viejo')).toBeTruthy();
  });

  // F26: dos registros históricos con el MISMO id. Cada fila muestra su propio comando y sus
  // propios metadatos; indexar por id haría que la segunda se llevara el de la primera.
  it('dos perfiles con el mismo id muestran cada uno sus datos', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [
            perfil({ id: 'dup', name: 'Primero', command: 'DXVK_HUD=1 %command%' }),
            perfil({ id: 'dup', name: 'Segundo', command: 'MANGOHUD=1 %command%' }),
          ],
          profileCommands: ['DXVK_HUD=1 %command%', 'MANGOHUD=1 %command%'],
          claves: ['steam:1623730', 'steam:1623730'],
          identidades: [
            { tipo: 'steam', appid: 1623730 } as const,
            { tipo: 'steam', appid: 1623730 } as const,
          ],
          idsAmbiguos: [true, true],
        })}
      />
    );

    fireEvent.click(screen.getByText('Palworld'));

    // Cada fila, desplegada por separado, lee **su** posición y no la del gemelo.
    fireEvent.click(screen.getByText('Primero'));
    expect(screen.getByText('DXVK_HUD=1 %command%')).toBeTruthy();

    fireEvent.click(screen.getByText('Segundo'));
    expect(screen.getByText('MANGOHUD=1 %command%')).toBeTruthy();
    // Al desplegar el segundo se pliega el anterior: no comparten comando.
    expect(screen.queryByText('DXVK_HUD=1 %command%')).toBeNull();

    // Y las acciones dependientes de id están bloqueadas, con el motivo a la vista.
    for (const boton of screen.getAllByText('Exportar')) {
      expect((boton as HTMLButtonElement).disabled).toBe(true);
    }
    for (const boton of screen.getAllByText('Eliminar')) {
      expect((boton as HTMLButtonElement).disabled).toBe(true);
    }
    expect(screen.getAllByRole('note').length).toBe(1);
  });

  // Con id único las acciones siguen disponibles: el bloqueo es del registro ambiguo, no de
  // todo el grupo.
  it('un perfil con id único conserva exportar y eliminar', () => {
    render(<PerfilesTab {...props({ idsAmbiguos: [false] })} />);
    fireEvent.click(screen.getByText('Palworld'));

    const exportar = screen.getByText('Exportar') as HTMLButtonElement;
    const eliminar = screen.getByText('Eliminar') as HTMLButtonElement;
    expect(exportar.disabled).toBe(false);
    expect(eliminar.disabled).toBe(false);
    expect(screen.queryByRole('note')).toBeNull();
  });

  // F25: la confirmación guarda el **conjunto exacto** de ids al abrirse, no un recuento que
  // se recalcula al pulsar «Eliminar».
  it('envía el conjunto exacto de ids que se confirmó', async () => {
    const onBorrarGrupo = vi.fn().mockResolvedValue(null);
    render(
      <PerfilesTab
        {...props({
          profiles: [
            perfil({ id: 'a', name: 'Uno' }),
            perfil({ id: 'b', name: 'Dos' }),
          ],
          profileCommands: ['x', 'y'],
          claves: ['steam:1623730', 'steam:1623730'],
          identidades: [
            { tipo: 'steam', appid: 1623730 } as const,
            { tipo: 'steam', appid: 1623730 } as const,
          ],
          onBorrarGrupo,
        })}
      />
    );

    // Abrir el menú del grupo y pedir el borrado colectivo.
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));

    // Confirmar.
    await act(async () => {
      fireEvent.click(screen.getByText('Eliminar 2 perfiles'));
    });

    expect(onBorrarGrupo).toHaveBeenCalledTimes(1);
    const [juego, ids] = onBorrarGrupo.mock.calls[0];
    expect(juego).toEqual({ tipo: 'steam', appid: 1623730 });
    // El conjunto **exacto**, no un número.
    expect(ids).toEqual(['a', 'b']);
  });

  // F25 (visual): si la colección cambia con el diálogo abierto, los textos y el botón
  // siguen mostrando el **número confirmado**, no el del grupo actual.
  it('el diálogo mantiene el número confirmado aunque cambie la colección', () => {
    const onBorrarGrupo = vi.fn().mockResolvedValue(null);
    const props2 = (extra: Partial<Parameters<typeof PerfilesTab>[0]> = {}) => ({
      ...props({
        profiles: [perfil({ id: 'a', name: 'Uno' }), perfil({ id: 'b', name: 'Dos' })],
        profileCommands: ['x', 'y'],
        claves: ['steam:1623730', 'steam:1623730'],
        identidades: [
          { tipo: 'steam', appid: 1623730 } as const,
          { tipo: 'steam', appid: 1623730 } as const,
        ],
        onBorrarGrupo,
      }),
      ...extra,
    });

    const { rerender } = render(<PerfilesTab {...props2()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));

    // Se confirmó un conjunto de 2.
    expect(screen.getByText(/¿Eliminar los 2 perfiles/)).toBeTruthy();

    // Mientras el diálogo sigue abierto, entra un tercer perfil en el grupo.
    rerender(
      <PerfilesTab
        {...props2({
          profiles: [
            perfil({ id: 'a', name: 'Uno' }),
            perfil({ id: 'b', name: 'Dos' }),
            perfil({ id: 'c', name: 'Tres' }),
          ],
          profileCommands: ['x', 'y', 'z'],
          claves: ['steam:1623730', 'steam:1623730', 'steam:1623730'],
          identidades: [
            { tipo: 'steam', appid: 1623730 } as const,
            { tipo: 'steam', appid: 1623730 } as const,
            { tipo: 'steam', appid: 1623730 } as const,
          ],
        })}
      />
    );

    // Sigue diciendo 2: no se recalcula la autorización.
    expect(screen.getByText(/¿Eliminar los 2 perfiles/)).toBeTruthy();
    expect(screen.queryByText(/¿Eliminar los 3 perfiles/)).toBeNull();
    expect(screen.getByText('Eliminar 2 perfiles')).toBeTruthy();

    // Y al confirmar se envía la instantánea original, no los tres.
    fireEvent.click(screen.getByText('Eliminar 2 perfiles'));
    expect(onBorrarGrupo.mock.calls[0][1]).toEqual(['a', 'b']);
  });

  // Cancelar no borra nada y cierra la confirmación.
  it('cancelar no borra ni envía nada', () => {
    const onBorrarGrupo = vi.fn();
    render(
      <PerfilesTab
        {...props({
          profiles: [perfil({ id: 'a' })],
          claves: ['steam:1623730'],
          identidades: [{ tipo: 'steam', appid: 1623730 } as const],
          onBorrarGrupo,
        })}
      />
    );

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    fireEvent.click(screen.getByText('Cancelar'));

    expect(onBorrarGrupo).not.toHaveBeenCalled();
    expect(screen.queryByText('Cancelar')).toBeNull();
  });

  // F22: un fallo de lectura no puede presentarse como «no tienes perfiles».
  it('muestra el error de lectura en vez del estado vacío', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [],
          claves: [],
          identidades: [],
          estadoDeLectura: 'error',
          errorDeLectura: 'JSON inválido en la línea 3',
        })}
      />
    );

    expect(screen.getByText('No se pudieron leer tus perfiles')).toBeTruthy();
    expect(screen.getByText('JSON inválido en la línea 3')).toBeTruthy();
    expect(screen.queryByText('No tienes perfiles guardados')).toBeNull();
  });

  it('en «cargando» no anuncia que no hay perfiles', () => {
    render(
      <PerfilesTab {...props({ profiles: [], claves: [], identidades: [], estadoDeLectura: 'cargando' })} />
    );
    expect(screen.getByText('Cargando perfiles…')).toBeTruthy();
    expect(screen.queryByText('No tienes perfiles guardados')).toBeNull();
  });
});

// ==================== F31: menú contextual ====================

describe('PerfilesTab · menú contextual del grupo (F31)', () => {
  /** Dos grupos acreditados, cada uno con un perfil. */
  const dosGrupos = (extra: Partial<Parameters<typeof PerfilesTab>[0]> = {}) =>
    props({
      profiles: [
        perfil({ id: 'a', name: 'Uno' }),
        perfil({ id: 'b', name: 'Dos', game_name: '7 Days to Die', appid: 251570 }),
      ],
      profileCommands: ['x', 'y'],
      claves: ['steam:1623730', 'steam:251570'],
      identidades: [
        { tipo: 'steam', appid: 1623730 } as const,
        { tipo: 'steam', appid: 251570 } as const,
      ],
      onBorrarGrupo: vi.fn().mockResolvedValue(null),
      ...extra,
    });

  const opcionDeBorrado = () => screen.queryAllByText('Eliminar todos los perfiles');

  it('los tres puntos abren el menú y lo vuelven a cerrar', () => {
    render(<PerfilesTab {...dosGrupos()} />);
    const disparador = screen.getByLabelText('Acciones de Palworld');

    expect(disparador.getAttribute('aria-expanded')).toBe('false');
    expect(opcionDeBorrado()).toHaveLength(0);

    fireEvent.click(disparador);
    expect(disparador.getAttribute('aria-expanded')).toBe('true');
    expect(opcionDeBorrado()).toHaveLength(1);

    fireEvent.click(disparador);
    expect(disparador.getAttribute('aria-expanded')).toBe('false');
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('solo hay un menú abierto a la vez: abrir otro cierra el anterior', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);

    fireEvent.click(screen.getByLabelText('Acciones de 7 Days to Die'));
    // Uno solo, y sigue abierto el del segundo grupo.
    expect(opcionDeBorrado()).toHaveLength(1);
    expect(
      screen.getByLabelText('Acciones de 7 Days to Die').getAttribute('aria-expanded')
    ).toBe('true');
    expect(screen.getByLabelText('Acciones de Palworld').getAttribute('aria-expanded')).toBe(
      'false'
    );
  });

  // El defecto observado: se elegía «Eliminar todos…», salía la confirmación y el menú
  // seguía pintado encima. Cancelar tampoco lo cerraba.
  it('elegir el borrado cierra el menú y abre la confirmación', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));

    expect(opcionDeBorrado()).toHaveLength(0);
    expect(screen.getByRole('alertdialog')).toBeTruthy();
  });

  it('cancelar cierra la confirmación sin dejar el menú abierto', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    fireEvent.click(screen.getByText('Cancelar'));

    expect(screen.queryByRole('alertdialog')).toBeNull();
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('pulsar fuera cierra el menú', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);

    // El encabezado de la pestaña, fuera de cualquier menú.
    fireEvent.click(screen.getByText('Tus configuraciones guardadas'));
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('un clic dentro del menú no lo cierra antes de tiempo', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    const menu = screen.getByRole('menu');
    // Un clic en el contenedor del menú (no en la opción) no debe cerrarlo: si no, elegir
    // sería imposible.
    fireEvent.click(menu);
    expect(opcionDeBorrado()).toHaveLength(1);
  });

  it('Escape cierra el menú', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);

    fireEvent.keyDown(document, { key: 'Escape' });
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('tras confirmar el borrado no queda ningún elemento flotante', async () => {
    const onBorrarGrupo = vi.fn().mockResolvedValue(null);
    render(<PerfilesTab {...dosGrupos({ onBorrarGrupo })} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    await act(async () => {
      fireEvent.click(screen.getByText('Eliminar 1 perfil'));
    });

    expect(onBorrarGrupo).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole('alertdialog')).toBeNull();
    expect(screen.queryByRole('menu')).toBeNull();
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('el menú es alcanzable y anunciado como tal', () => {
    render(<PerfilesTab {...dosGrupos()} />);
    const disparador = screen.getByLabelText('Acciones de Palworld');

    expect(disparador.getAttribute('aria-haspopup')).toBe('menu');
    fireEvent.click(disparador);

    const menu = screen.getByRole('menu');
    expect(menu).toBeTruthy();
    expect(screen.getByRole('menuitem')).toBeTruthy();
  });
});

// ==================== F32: singular y plural ====================

describe('PerfilesTab · concordancia de la confirmación (F32)', () => {
  it('un solo perfil se anuncia en singular', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [perfil({ id: 'a', name: 'Único', game_name: 'Dune Awakening' })],
          profileCommands: ['x'],
          claves: ['heronite:abc'],
          identidades: [{ tipo: 'externo', lanzador: 'heronite', id: 'abc' } as const],
          onBorrarGrupo: vi.fn().mockResolvedValue(null),
        })}
      />
    );

    fireEvent.click(screen.getByLabelText('Acciones de Dune Awakening'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));

    expect(screen.getByText('¿Eliminar el perfil de «Dune Awakening»?')).toBeTruthy();
    expect(
      screen.getByText(
        'Se eliminará exactamente 1 perfil de este juego. No se puede deshacer.'
      )
    ).toBeTruthy();
    expect(screen.getByText('Eliminar 1 perfil')).toBeTruthy();
    // El texto defectuoso no aparece.
    expect(screen.queryByText(/los 1 perfil/)).toBeNull();
  });

  it('varios perfiles se anuncian en plural', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [
            perfil({ id: 'a', name: 'Uno', game_name: '7 Days to Die', appid: 251570 }),
            perfil({ id: 'b', name: 'Dos', game_name: '7 Days to Die', appid: 251570 }),
          ],
          profileCommands: ['x', 'y'],
          claves: ['steam:251570', 'steam:251570'],
          identidades: [
            { tipo: 'steam', appid: 251570 } as const,
            { tipo: 'steam', appid: 251570 } as const,
          ],
          onBorrarGrupo: vi.fn().mockResolvedValue(null),
        })}
      />
    );

    fireEvent.click(screen.getByLabelText('Acciones de 7 Days to Die'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));

    expect(screen.getByText('¿Eliminar los 2 perfiles de «7 Days to Die»?')).toBeTruthy();
    expect(
      screen.getByText(
        'Se eliminarán exactamente 2 perfiles de este juego. No se puede deshacer.'
      )
    ).toBeTruthy();
    expect(screen.getByText('Eliminar 2 perfiles')).toBeTruthy();
  });

  it('conserva los avisos de irreversibilidad y de que no toca Steam', () => {
    render(
      <PerfilesTab
        {...props({
          onBorrarGrupo: vi.fn().mockResolvedValue(null),
        })}
      />
    );

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));

    expect(screen.getByText(/No se puede deshacer/)).toBeTruthy();
    expect(screen.getByText(/No se modifica Steam ni se borra el juego/)).toBeTruthy();
  });
});

// ==================== F33 / O01: lanzador y carátula alternativa ====================

describe('PerfilesTab · lanzador y carátula alternativa (F33/O01)', () => {
  it('muestra el lanzador acreditado junto al recuento', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [perfil({ id: 'a', name: 'Uno', game_name: 'Dune Awakening' })],
          profileCommands: ['x'],
          claves: ['heronite:abc'],
          identidades: [{ tipo: 'externo', lanzador: 'heronite', id: 'abc' } as const],
        })}
      />
    );
    expect(screen.getByText('Heronite · 1 perfil guardado')).toBeTruthy();
  });

  it('Steam se muestra como Steam aunque el perfil no declare lanzador', () => {
    render(<PerfilesTab {...props()} />);
    expect(screen.getByText('Steam · 1 perfil guardado')).toBeTruthy();
  });

  it('los perfiles sin asociación conservan su presentación diferenciada', () => {
    render(
      <PerfilesTab
        {...props({
          profiles: [perfil({ id: 'h', name: 'Histórico' })],
          profileCommands: ['x'],
          claves: [null],
          identidades: [{ tipo: 'sin_identidad' } as const],
        })}
      />
    );
    expect(screen.getByText('Perfiles sin asociación')).toBeTruthy();
    expect(screen.getByText(/Sin juego acreditado · 1 perfil/)).toBeTruthy();
  });

  it('sin carátula pinta una alternativa de las mismas proporciones, no un hueco vacío', async () => {
    vi.mocked(api.getLocalCover).mockResolvedValue(null);
    const { container } = render(<PerfilesTab {...props()} />);
    await waitFor(() => expect(container.querySelector('img')).toBeTruthy());
    fireEvent.error(container.querySelector('img')!);
    const alternativa = container.querySelector('[data-caratula="alternativa"]');
    expect(alternativa).toBeTruthy();
    expect(alternativa?.parentElement?.className).toContain('aspect-[3/4]');
    expect(alternativa?.querySelector('svg')).toBeTruthy();
    expect(container.querySelector('img')).toBeNull();
  });

  it('sin asociación usa el icono de archivo', () => {
    const { container } = render(
      <PerfilesTab
        {...props({
          profiles: [perfil({ id: 'h', name: 'Histórico' })],
          profileCommands: ['x'],
          claves: [null],
          identidades: [{ tipo: 'sin_identidad' } as const],
        })}
      />
    );
    const alternativa = container.querySelector('[data-caratula="alternativa"]');
    expect(alternativa?.querySelector('svg')).toBeTruthy();
  });

  it('con carátula local disponible se usa antes del CDN', async () => {
    const local = 'data:image/jpeg;base64,AAAA';
    vi.mocked(api.getLocalCover).mockResolvedValue(local);
    const { container } = render(<PerfilesTab {...props()} />);
    await waitFor(() => expect(container.querySelector('img')?.getAttribute('src')).toBe(local));
    expect(container.querySelector('[data-caratula="alternativa"]')).toBeTruthy();
    fireEvent.load(container.querySelector('img')!);
    expect(container.querySelector('[data-caratula="alternativa"]')).toBeNull();
  });
});

// ==================== F31-A: clic fuera del contenedor de PerfilesTab ====================

/**
 * El defecto validado en CachyOS: el menú se cerraba con Escape y al pulsar otro grupo,
 * pero seguía abierto al pulsar fuera de la pestaña (barra lateral, cabecera, cualquier
 * otra zona de la aplicación).
 *
 * La causa era que el clic exterior se escuchaba en el `onClick` del propio contenedor de
 * `PerfilesTab`: un clic en cualquier otro sitio de la ventana nunca pasaba por ahí.
 *
 * Estas pruebas montan además elementos **fuera** del componente para que el clic se
 * origine de verdad fuera de su subárbol del DOM, no solo fuera del menú.
 */
describe('PerfilesTab · clic fuera del contenedor (F31-A)', () => {
  const dosGrupos = (extra: Partial<Parameters<typeof PerfilesTab>[0]> = {}) =>
    props({
      profiles: [
        perfil({ id: 'a', name: 'Uno' }),
        perfil({ id: 'b', name: 'Dos', game_name: '7 Days to Die', appid: 251570 }),
      ],
      profileCommands: ['x', 'y'],
      claves: ['steam:1623730', 'steam:251570'],
      identidades: [
        { tipo: 'steam', appid: 1623730 } as const,
        { tipo: 'steam', appid: 251570 } as const,
      ],
      onBorrarGrupo: vi.fn().mockResolvedValue(null),
      ...extra,
    });

  const opcionDeBorrado = () => screen.queryAllByText('Eliminar todos los perfiles');

  /** Monta la pestaña junto a otros elementos de la aplicación, fuera de su subárbol. */
  function montarConRestoDeLaApp(propsTab: Parameters<typeof PerfilesTab>[0]) {
    const { container } = render(
      <div>
        <aside>
          <button type="button">Biblioteca</button>
        </aside>
        <header>
          <button type="button">Ajustes</button>
        </header>
        <main>
          <PerfilesTab {...propsTab} />
        </main>
      </div>
    );
    return container;
  }

  it('pulsar en la barra lateral cierra el menú', () => {
    const container = montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);

    const biblioteca = screen.getByText('Biblioteca');
    // Es realmente ajeno al componente: no está dentro de ninguna parte de PerfilesTab.
    expect(container.querySelector('main')?.contains(biblioteca)).toBe(false);
    fireEvent.click(biblioteca);

    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('pulsar en la cabecera de la aplicación cierra el menú', () => {
    montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de 7 Days to Die'));
    expect(opcionDeBorrado()).toHaveLength(1);

    fireEvent.click(screen.getByText('Ajustes'));
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('pulsar directamente en el fondo de la aplicación cierra el menú', () => {
    const container = montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);

    // El nodo raíz que envuelve todo: ni barra lateral ni cabecera ni pestaña.
    fireEvent.click(container.firstElementChild as Element);
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('con el menú cerrado, un clic fuera no rompe nada', () => {
    montarConRestoDeLaApp(dosGrupos());

    // Sin menú abierto no hay listener que interfiera.
    fireEvent.click(screen.getByText('Biblioteca'));
    expect(opcionDeBorrado()).toHaveLength(0);

    // Y el menú sigue abriéndose con normalidad después.
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);
  });

  it('el clic dentro del menú no lo cierra', () => {
    montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByRole('menu'));
    expect(opcionDeBorrado()).toHaveLength(1);
  });

  it('el disparador sigue abriendo y cerrando con un solo gesto', () => {
    montarConRestoDeLaApp(dosGrupos());
    const disparador = screen.getByLabelText('Acciones de Palworld');

    fireEvent.click(disparador);
    expect(opcionDeBorrado()).toHaveLength(1);

    // El listener de documento no debe cerrarlo antes de que su propio onClick lo abra/cierre.
    fireEvent.click(disparador);
    expect(opcionDeBorrado()).toHaveLength(0);

    fireEvent.click(disparador);
    expect(opcionDeBorrado()).toHaveLength(1);
  });

  it('abrir otro menú cierra el anterior y el de documento no lo reabre', () => {
    montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByLabelText('Acciones de 7 Days to Die'));

    expect(opcionDeBorrado()).toHaveLength(1);
    expect(
      screen.getByLabelText('Acciones de 7 Days to Die').getAttribute('aria-expanded')
    ).toBe('true');
  });

  it('Escape sigue cerrando después de haber pulsado fuera', () => {
    montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Biblioteca'));
    expect(opcionDeBorrado()).toHaveLength(0);

    // Reabrir y cerrar con Escape sigue funcionando: no quedó estado sucio.
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);
    fireEvent.keyDown(document, { key: 'Escape' });
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('elegir el borrado y cancelar no deja menú residual', async () => {
    montarConRestoDeLaApp(dosGrupos());

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    expect(screen.getByRole('alertdialog')).toBeTruthy();
    expect(opcionDeBorrado()).toHaveLength(0);

    fireEvent.click(screen.getByText('Cancelar'));
    expect(screen.queryByRole('alertdialog')).toBeNull();
    expect(opcionDeBorrado()).toHaveLength(0);
  });

  it('no acumula listeners: tras varios ciclos, un solo clic cierra y no pasa nada más', () => {
    montarConRestoDeLaApp(dosGrupos());

    // Abrir y cerrar varias veces. Si los listeners se acumularan, cada cierre ejecutaría
    // el de todas las aperturas anteriores: el síntoma sería un estado que cambia de más.
    for (let i = 0; i < 3; i++) {
      fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
      expect(opcionDeBorrado()).toHaveLength(1);
      fireEvent.click(screen.getByText('Biblioteca'));
      expect(opcionDeBorrado()).toHaveLength(0);
    }

    // Estado limpio: abrir una vez más da exactamente un menú, y el grupo sigue operable.
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    expect(opcionDeBorrado()).toHaveLength(1);
    expect(screen.getByRole('menu')).toBeTruthy();
    fireEvent.click(screen.getByText('Biblioteca'));
    expect(opcionDeBorrado()).toHaveLength(0);
    expect(screen.queryByRole('menu')).toBeNull();
  });

  it('cerrar el menú desmonta el listener de documento', () => {
    const quitar = vi.spyOn(document, 'removeEventListener');
    const { unmount } = render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    // Al desmontar con el menú abierto también se retira.
    unmount();

    const retirados = quitar.mock.calls.filter(([evento]) => evento === 'click').length;
    expect(retirados).toBeGreaterThanOrEqual(1);
    quitar.mockRestore();
  });
});


// 6.5.F.4.B.1 — cuadrícula y navegación contextual.
describe('PerfilesTab · UX-05', () => {
  const dosJuegos = () => props({
    profiles: [perfil(), perfil({ id: 'p2', name: 'Calidad', appid: 251570, game_name: '7 Days to Die' })],
    profileCommands: ['DXVK_HUD=1 %command%', 'otro'],
    claves: ['steam:1623730', 'steam:251570'],
    identidades: [{ tipo: 'steam', appid: 1623730 }, { tipo: 'steam', appid: 251570 }],
    onBorrarGrupo: vi.fn().mockResolvedValue(null),
  });

  it('[F4.B1.R01] abre exclusivamente el grupo y vuelve a la cuadrícula con foco y scroll', () => {
    const scroller = document.createElement('div');
    const contenidoRef = { current: scroller };
    const datos = dosJuegos();
    const { container } = render(<PerfilesTab {...datos} contenidoRef={contenidoRef} />);
    const grid = container.querySelector('.grid.grid-cols-2');
    expect(grid?.classList.contains('xl:grid-cols-6')).toBe(true);
    expect(grid?.querySelectorAll('[class*="aspect-[3/4]"]')).toHaveLength(2);
    scroller.scrollTop = 137;
    const tarjeta = screen.getByRole('button', { name: /Palworld.*1 perfil guardado/ });
    fireEvent.click(tarjeta);
    const retorno = screen.getByRole('button', { name: 'Volver a perfiles' });
    expect(document.activeElement).toBe(retorno);
    expect(scroller.scrollTop).toBe(0);
    expect(screen.queryByText('7 Days to Die')).toBeNull();
    expect(container.querySelector('.grid.grid-cols-2')).toBeNull();
    expect(screen.getByText('Rendimiento')).toBeTruthy();
    expect(screen.queryByText('Calidad')).toBeNull();
    expect(datos.onCopy).not.toHaveBeenCalled();
    expect(datos.onExport).not.toHaveBeenCalled();
    expect(datos.onDelete).not.toHaveBeenCalled();
    fireEvent.click(retorno);
    expect(screen.getByText('7 Days to Die')).toBeTruthy();
    expect(screen.queryByText('Rendimiento')).toBeNull();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: /Palworld.*1 perfil guardado/ }));
    expect(scroller.scrollTop).toBe(137);
  });

  it('[F4.B1.R02] conserva el grupo durante una recarga y no conserva una fila por posición', () => {
    const datos = dosJuegos();
    const { rerender } = render(<PerfilesTab {...datos} />);
    fireEvent.click(screen.getByText('Palworld'));
    fireEvent.click(screen.getByText('Rendimiento'));
    expect(screen.getByText('DXVK_HUD=1 %command%')).toBeTruthy();
    rerender(<PerfilesTab {...datos} estadoDeLectura="cargando" />);
    expect(screen.getByText('Cargando perfiles…')).toBeTruthy();
    rerender(<PerfilesTab {...datos} estadoDeLectura="disponible" />);
    expect(screen.getByRole('button', { name: 'Volver a perfiles' })).toBeTruthy();
    expect(screen.getByText('Rendimiento')).toBeTruthy();
    expect(screen.queryByText('7 Days to Die')).toBeNull();
    expect(screen.queryByText('DXVK_HUD=1 %command%')).toBeNull();
  });

  it('[F4.B1.R03] si el grupo desaparece al recargar, vuelve a la cuadrícula y no reabre al reaparecer', () => {
    const datos = dosJuegos();
    const { rerender } = render(<PerfilesTab {...datos} />);
    fireEvent.click(screen.getByText('Palworld'));
    rerender(<PerfilesTab {...datos} estadoDeLectura="cargando" />);
    rerender(<PerfilesTab {...datos} profiles={datos.profiles.slice(1)} claves={datos.claves.slice(1)}
      identidades={datos.identidades.slice(1)} profileCommands={datos.profileCommands.slice(1)} />);
    expect(screen.queryByRole('button', { name: 'Volver a perfiles' })).toBeNull();
    expect(screen.getByText('7 Days to Die')).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Tus configuraciones guardadas' }));
    rerender(<PerfilesTab {...datos} />);
    expect(screen.getByText('Palworld')).toBeTruthy();
    expect(screen.queryByText('Rendimiento')).toBeNull();
  });

  it('[F4.B1.R04] los perfiles sin asociación se gestionan sin fabricar carátula ni menú de juego', () => {
    const datos = props({ claves: [null], identidades: [null], onBorrarGrupo: vi.fn() });
    render(<PerfilesTab {...datos} />);
    expect(api.getLocalCover).not.toHaveBeenCalled();
    fireEvent.click(screen.getByText('Perfiles sin asociación'));
    expect(screen.getByText('Rendimiento')).toBeTruthy();
    expect(screen.queryByLabelText(/Acciones de/)).toBeNull();
    fireEvent.click(screen.getByText('Copiar'));
    fireEvent.click(screen.getByText('Exportar'));
    fireEvent.click(screen.getByText('Eliminar'));
    expect(datos.onCopy).toHaveBeenCalledWith(datos.profiles[0]);
    expect(datos.onExport).toHaveBeenCalledWith(datos.profiles[0]);
    expect(datos.onDelete).toHaveBeenCalledWith(datos.profiles[0]);
    expect(datos.onBorrarGrupo).not.toHaveBeenCalled();
    fireEvent.click(screen.getByText('Volver a perfiles'));
    expect(screen.getByText('Perfiles sin asociación')).toBeTruthy();
  });

  it('confirma exclusivamente los ids sin asociación y permite cancelar con Escape', async () => {
    const onBorrarGrupo = vi.fn().mockResolvedValue(null);
    const datos = props({ claves: [null], identidades: [null], onBorrarGrupo });
    render(<PerfilesTab {...datos} />);
    expect(screen.queryByText('Eliminar todos')).toBeNull();
    fireEvent.click(screen.getByText('Perfiles sin asociación'));
    fireEvent.click(screen.getByText('Eliminar todos'));
    fireEvent.keyDown(document, { key: 'Escape' });
    expect(onBorrarGrupo).not.toHaveBeenCalled();
    expect(screen.queryByRole('alertdialog')).toBeNull();
    fireEvent.click(screen.getByText('Eliminar todos'));
    fireEvent.click(screen.getByText('Eliminar 1 perfil'));
    expect(onBorrarGrupo).toHaveBeenCalledWith(null, [datos.profiles[0].id]);
  });

  it('[F4.B1.R05] conserva las acciones globales de importación y exportación dentro del grupo', () => {
    const datos = props();
    render(<PerfilesTab {...datos} />);
    fireEvent.click(screen.getByText('Palworld'));
    fireEvent.click(screen.getByText('Importar perfil'));
    fireEvent.click(screen.getByText('Exportar todos'));
    expect(datos.onImportar).toHaveBeenCalledTimes(1);
    expect(datos.onExportarTodos).toHaveBeenCalledTimes(1);
  });

  it('[F4.B1.R06] pluraliza el recuento y conserva el conjunto exacto en la vista contextual', async () => {
    const datos = props({
      profiles: [perfil(), perfil({ id: 'p2', name: 'Otro' })],
      profileCommands: ['uno', 'dos'],
      claves: ['steam:1623730', 'steam:1623730'],
      identidades: [{ tipo: 'steam', appid: 1623730 }, { tipo: 'steam', appid: 1623730 }],
      onBorrarGrupo: vi.fn().mockResolvedValue(null),
    });
    render(<PerfilesTab {...datos} />);
    expect(screen.getByText('Steam · 2 perfiles guardados')).toBeTruthy();
    fireEvent.click(screen.getByText('Palworld'));
    expect(screen.getByText('Steam · 2 perfiles guardados')).toBeTruthy();
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    expect(document.activeElement).toBe(screen.getByText('Cancelar'));
    fireEvent.click(screen.getByText('Cancelar'));
    expect(document.activeElement).toBe(screen.getByLabelText('Acciones de Palworld'));
    expect(datos.onBorrarGrupo).not.toHaveBeenCalled();
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    await act(async () => { fireEvent.click(screen.getByText('Eliminar 2 perfiles')); });
    expect(datos.onBorrarGrupo).toHaveBeenCalledWith({ tipo: 'steam', appid: 1623730 }, ['p1', 'p2']);
  });

  it('[F4.B1.R07] consulta solo el AppID acreditado, espera la carátula local y luego usa CDN', async () => {
    let resolver!: (value: string | null) => void;
    vi.mocked(api.getLocalCover).mockReturnValue(new Promise(resolve => { resolver = resolve; }));
    const { container } = render(<PerfilesTab {...props({ profiles: [perfil({ appid: 999 })] })} />);
    expect(api.getLocalCover).toHaveBeenCalledWith('steam', 1623730, undefined, undefined);
    expect(container.querySelector('img')).toBeNull();
    await act(async () => { resolver(null); });
    expect(container.querySelector('img')?.getAttribute('src')).toContain('/steam/apps/1623730/');
  });

  it('[F4.B1.R08] si falla la decodificación local, intenta CDN; si falla CDN, muestra marcador', async () => {
    vi.mocked(api.getLocalCover).mockResolvedValue('data:image/jpeg;base64,ROTA');
    const { container } = render(<PerfilesTab {...props()} />);
    await waitFor(() => expect(container.querySelector('img')?.getAttribute('src')).toContain('ROTA'));
    fireEvent.error(container.querySelector('img')!);
    expect(container.querySelector('img')?.getAttribute('src')).toContain('/steam/apps/1623730/');
    fireEvent.error(container.querySelector('img')!);
    expect(container.querySelector('img')).toBeNull();
    expect(container.querySelector('[data-caratula="alternativa"]')).toBeTruthy();
  });

  it('[F4.B1.R09] un perfil externo con AppID bruto no obtiene arte de Steam', () => {
    const { container } = render(<PerfilesTab {...props({
      claves: ['heronite:abc'], identidades: [{ tipo: 'externo', lanzador: 'heronite', id: 'abc' }],
    })} />);
    expect(api.getLocalCover).not.toHaveBeenCalled();
    expect(container.querySelector('img')).toBeNull();
    expect(container.querySelector('[data-caratula="alternativa"]')).toBeTruthy();
  });

  it('[F4.B1.R10] si falla la lectura local, el CDN sigue disponible', async () => {
    vi.mocked(api.getLocalCover).mockRejectedValue(new Error('EACCES'));
    const { container } = render(<PerfilesTab {...props()} />);
    await waitFor(() => expect(container.querySelector('img')?.getAttribute('src')).toContain('/steam/apps/1623730/'));
  });

  it('[F4.B1.R11] si la lectura de perfiles falla, no se reabre el grupo después de reintentar', () => {
    const datos = dosJuegos();
    const { rerender } = render(<PerfilesTab {...datos} />);
    fireEvent.click(screen.getByText('Palworld'));
    rerender(<PerfilesTab {...datos} estadoDeLectura="error" errorDeLectura="EACCES" />);
    expect(screen.getByText('No se pudieron leer tus perfiles')).toBeTruthy();
    expect(screen.queryByText('Rendimiento')).toBeNull();
    rerender(<PerfilesTab {...datos} />);
    expect(screen.queryByText('Rendimiento')).toBeNull();
    expect(screen.getByText('Palworld')).toBeTruthy();
  });

  it('[F4.B1.R12] confirma el conjunto anunciado incluso tras una recarga, no el nuevo', async () => {
    const datos = props({ onBorrarGrupo: vi.fn().mockResolvedValue(null) });
    const { rerender } = render(<PerfilesTab {...datos} />);
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    expect(screen.getByText('Eliminar 1 perfil')).toBeTruthy();
    rerender(<PerfilesTab {...datos} estadoDeLectura="cargando" />);
    expect(screen.queryByRole('alertdialog')).toBeNull();
    rerender(<PerfilesTab {...datos} profiles={[...datos.profiles, perfil({ id: 'nuevo' })]}
      profileCommands={['uno', 'dos']} claves={['steam:1623730', 'steam:1623730']}
      identidades={[{ tipo: 'steam', appid: 1623730 }, { tipo: 'steam', appid: 1623730 }]} />);
    expect(screen.getByText('Steam · 2 perfiles guardados')).toBeTruthy();
    expect(screen.getByText('Eliminar 1 perfil')).toBeTruthy();
    await act(async () => { fireEvent.click(screen.getByText('Eliminar 1 perfil')); });
    expect(datos.onBorrarGrupo).toHaveBeenCalledWith({ tipo: 'steam', appid: 1623730 }, ['p1']);
    expect(document.activeElement).toBe(screen.getByLabelText('Acciones de Palworld'));
  });

  it('[F4.B1.R13] la portada de otro grupo no se publica al resolver una petición obsoleta', async () => {
    let resolverAnterior!: (value: string | null) => void;
    let resolverNueva!: (value: string | null) => void;
    vi.mocked(api.getLocalCover)
      .mockReturnValueOnce(new Promise(resolve => { resolverAnterior = resolve; }))
      .mockReturnValueOnce(new Promise(resolve => { resolverNueva = resolve; }));
    const { container, rerender } = render(<PerfilesTab {...props()} />);
    rerender(<PerfilesTab {...props({
      profiles: [perfil({ appid: 251570, game_name: '7 Days to Die' })],
      claves: ['steam:251570'], identidades: [{ tipo: 'steam', appid: 251570 }],
    })} />);
    await act(async () => { resolverAnterior('data:image/jpeg;base64,ANTERIOR'); });
    expect(container.querySelector('img')).toBeNull();
    await act(async () => { resolverNueva('data:image/jpeg;base64,NUEVA'); });
    expect(container.querySelector('img')?.getAttribute('src')).toContain('NUEVA');
  });

});

// 6.5.F.4.B.1.R1 — coherencia con Mi biblioteca y retorno lateral.
describe('PerfilesTab · refinamiento R1', () => {
  it('[F4.B1.R1.01] delimita la cuadrícula como Mi biblioteca y hace visible el retorno', () => {
    const { container } = render(<PerfilesTab {...props()} />);
    expect(container.firstElementChild?.classList.contains('max-w-6xl')).toBe(true);
    expect(container.firstElementChild?.classList.contains('mx-auto')).toBe(true);
    expect(container.querySelector('.grid.grid-cols-2')?.className).toBe(
      'grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4'
    );
    fireEvent.click(screen.getByText('Palworld'));
    const retorno = screen.getByRole('button', { name: 'Volver a perfiles' });
    for (const clase of ['px-4', 'py-2', 'border', 'font-semibold', 'text-[var(--text)]']) {
      expect(retorno.classList.contains(clase)).toBe(true);
    }
  });

  it('[F4.B1.R1.02] el acceso lateral comparte el retorno, cancela la confirmación y restaura foco y scroll', () => {
    const datos = props({ onBorrarGrupo: vi.fn().mockResolvedValue(null) });
    const scroller = document.createElement('div');
    const contenidoRef = { current: scroller };
    const { rerender } = render(<PerfilesTab {...datos} contenidoRef={contenidoRef} solicitudRaiz={3} />);
    scroller.scrollTop = 137;
    fireEvent.click(screen.getByText('Palworld'));
    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles'));
    expect(screen.getByRole('alertdialog')).toBeTruthy();
    rerender(<PerfilesTab {...datos} contenidoRef={contenidoRef} solicitudRaiz={4} />);
    expect(screen.queryByRole('alertdialog')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Volver a perfiles' })).toBeNull();
    expect(screen.queryByText('Rendimiento')).toBeNull();
    expect(datos.onBorrarGrupo).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: /Palworld.*1 perfil guardado/ }));
    expect(scroller.scrollTop).toBe(137);
    // La intención ya consumida no impide volver a abrir el grupo.
    fireEvent.click(screen.getByText('Palworld'));
    rerender(<PerfilesTab {...datos} contenidoRef={contenidoRef} solicitudRaiz={4} />);
    expect(screen.getByRole('button', { name: 'Volver a perfiles' })).toBeTruthy();
    rerender(<PerfilesTab {...datos} contenidoRef={contenidoRef} solicitudRaiz={5} />);
    expect(screen.queryByText('Rendimiento')).toBeNull();
  });

  it('[F4.B1.R1.03] si se solicita volver durante la lectura, el grupo no reaparece al terminar', () => {
    const datos = props();
    const { rerender } = render(<PerfilesTab {...datos} solicitudRaiz={0} />);
    fireEvent.click(screen.getByText('Palworld'));
    rerender(<PerfilesTab {...datos} solicitudRaiz={0} estadoDeLectura="cargando" />);
    expect(screen.getByRole('status')).toBeTruthy();
    rerender(<PerfilesTab {...datos} solicitudRaiz={1} estadoDeLectura="cargando" />);
    rerender(<PerfilesTab {...datos} solicitudRaiz={1} />);
    expect(screen.getByRole('button', { name: /Palworld.*1 perfil guardado/ })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Volver a perfiles' })).toBeNull();
    expect(screen.queryByText('Rendimiento')).toBeNull();
  });
});
