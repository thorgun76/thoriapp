import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { LibraryView } from './LibraryView';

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

describe('LibraryView: avisos de juegos ocultos', () => {
  // Heronite no borra la entrada al desinstalar (guarda las horas jugadas), así que
  // esos juegos se ocultan de la lista. Antes se avisaba con un recuento («199 juegos
  // desinstalados en Heronite no se muestran»): era ruido en la cabecera, un número que
  // no se puede usar para nada. Ya no se dice nada.
  it('no avisa de los juegos de Heronite desinstalados', () => {
    renderLibrary({ heroniteUninstalled: 199 });

    expect(screen.queryByText(/desinstalado/i)).toBeNull();
    expect(screen.queryByText(/Heronite no se muestran/i)).toBeNull();
  });

  it('no dice nada si no hay desinstalados', () => {
    renderLibrary({ heroniteUninstalled: 0 });

    expect(screen.queryByText(/desinstalado/i)).toBeNull();
  });

  it('mantiene el aviso de duplicados de Steam', () => {
    // Ese sí se queda: evita que el usuario crea que la app ha perdido juegos.
    renderLibrary({ hiddenDuplicates: 1, heroniteUninstalled: 4 });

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
  const detectados = { steam: 3, lutris: 1, heroic: 0, heronite: 0 };

  it('1. biblioteca realmente vacía: no hay ningún juego detectado', () => {
    renderLibrary({ detectedTotal: 0 });

    expect(screen.getByText('No se encontraron juegos')).toBeTruthy();
    expect(screen.getByText(/no ha detectado ningún juego instalado/i)).toBeTruthy();
  });

  it('1b. vacío real tiene prioridad sobre cualquier filtro activo', () => {
    // Sin juegos detectados, no importa el filtro: la causa no es el filtro.
    renderLibrary({ detectedTotal: 0, launcherFilter: 'lutris', queryActive: true });

    expect(screen.getByText(/no ha detectado ningún juego instalado/i)).toBeTruthy();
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
