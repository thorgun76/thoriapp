import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { PerfilesTab } from './PerfilesTab';
import type { Profile } from '../lib/types';

afterEach(cleanup);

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
    expect(screen.getAllByText('Steam · 1 perfil')).toHaveLength(2);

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));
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

  const opcionDeBorrado = () => screen.queryAllByText('Eliminar todos los perfiles del juego');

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));

    expect(opcionDeBorrado()).toHaveLength(0);
    expect(screen.getByRole('alertdialog')).toBeTruthy();
  });

  it('cancelar cierra la confirmación sin dejar el menú abierto', () => {
    render(<PerfilesTab {...dosGrupos()} />);

    fireEvent.click(screen.getByLabelText('Acciones de Palworld'));
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));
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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));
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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));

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
    expect(screen.getByText('Heronite · 1 perfil')).toBeTruthy();
  });

  it('Steam se muestra como Steam aunque el perfil no declare lanzador', () => {
    render(<PerfilesTab {...props()} />);
    expect(screen.getByText('Steam · 1 perfil')).toBeTruthy();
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

  it('sin carátula pinta una alternativa, no un hueco vacío', () => {
    const { container } = render(<PerfilesTab {...props()} />);
    const alternativa = container.querySelector('[data-caratula="alternativa"]');
    expect(alternativa).toBeTruthy();
    // Conserva las dimensiones de la carátula.
    expect(alternativa?.className).toContain('w-8');
    expect(alternativa?.className).toContain('h-11');
    // Lleva un icono, no está vacía.
    expect(alternativa?.querySelector('svg')).toBeTruthy();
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

  it('con carátula disponible se sigue usando la carátula', () => {
    const { container } = render(
      <PerfilesTab {...props({ caratulas: { 'steam:1623730': 'https://ejemplo/x.jpg' } })} />
    );
    expect(container.querySelector('img')).toBeTruthy();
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

  const opcionDeBorrado = () => screen.queryAllByText('Eliminar todos los perfiles del juego');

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
    fireEvent.click(screen.getByText('Eliminar todos los perfiles del juego'));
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
