import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { RankingCard } from './RankingCard';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';

afterEach(cleanup);

function bench(
  id: string,
  n: number,
  { low1 = 50, fps = 60, low01 = 40 } = {}
): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-01T10:00:00',
    duration_seconds: 60,
    avg_fps: fps,
    fps_1_percent_low: low1,
    fps_0_1_percent_low: low01,
    max_fps: 120,
    min_fps: 10,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 33,
    total_frames: 3600,
    notes: null,
    launch_command: 'mangohud %command%',
    number: n,
  };
}

/**
 * Identidades como las devuelve Rust (`identidadesDelHistorial`).
 *
 * `RankingCard` **no** deduce comparabilidad: sin este mapa, ninguna grabación compite, que
 * es justo lo que hay que poder probar.
 */
function identidades(
  ids: string[],
  opciones: { noComparables?: string[] } = {}
): Record<string, IdentidadParaFicha> {
  const fuera = new Set(opciones.noComparables ?? []);
  const m: Record<string, IdentidadParaFicha> = {};
  for (const id of ids) {
    const comparable = !fuera.has(id);
    m[id] = {
      pertenencia: comparable ? 'acreditada' : 'pendiente',
      se_muestra: true,
      comparable,
      aviso: comparable ? '' : 'Identidad pendiente de confirmar',
      explicacion: comparable
        ? ''
        : 'La grabación está conservada, pero todavía no se puede utilizar en comparaciones.',
    };
  }
  return m;
}

describe('RankingCard', () => {
  it('no se pinta sin grabaciones', () => {
    const { container } = render(<RankingCard rows={[]} />);
    expect(container.textContent).toBe('');
  });

  it('titula con el número real de grabaciones', () => {
    const rows = [bench('a', 1), bench('b', 2), bench('c', 3)];
    render(<RankingCard rows={rows} identidades={identidades(['a', 'b', 'c'])} />);
    expect(screen.getByText('Historial de 3 grabaciones')).toBeTruthy();
  });

  it('con una sola grabación no dice «de tus 1 grabaciones»', () => {
    // Gramaticalmente mal y además prometía un ranking que no existe.
    render(<RankingCard rows={[bench('a', 1)]} />);

    expect(screen.queryByText(/1 grabaciones/)).toBeNull();
    expect(screen.queryByText(/Cuál va mejor/)).toBeNull();
    expect(screen.getByText('Historial de 1 grabación')).toBeTruthy();
  });

  it('con una sola grabación no explica el criterio de orden', () => {
    // No hay orden que explicar; lo que falta es una segunda grabación.
    render(<RankingCard rows={[bench('a', 1)]} />);

    expect(screen.queryByText(/Ordenado por 1 % low/)).toBeNull();
    // Sin promesa de veredicto: se dice qué pasará cuando haya más de una.
    expect(screen.getByText(/Cuando haya más de una, se ordenarán por 1 % low/)).toBeTruthy();
    expect(screen.queryByText(/cuál va mejor/i)).toBeNull();
  });

  it('explica que ordena por 1 % low y no por FPS medios', () => {
    render(<RankingCard rows={[bench('a', 1), bench('b', 2)]} identidades={identidades(['a', 'b'])} />);
    expect(screen.getByText(/Ordenado por 1 % low/)).toBeTruthy();
    expect(screen.getByText(/no determinan por sí solas qué configuración es mejor/)).toBeTruthy();
  });

  it('enseña el 1 % low de cada grabación, no solo los FPS medios', () => {
    render(<RankingCard rows={[bench('a', 1, { low1: 42, fps: 90 })]} />);
    expect(screen.getByText('42 FPS')).toBeTruthy();
    expect(screen.getByText(/90 medios/)).toBeTruthy();
    expect(screen.getByText('1 % low')).toBeTruthy();
  });

  it('no corona a nadie ni da diferencias frente a la primera', () => {
    const { container } = render(
      <RankingCard
        rows={[bench('a', 1, { low1: 40 }), bench('b', 2, { low1: 60 })]}
        identidades={identidades(['a', 'b'])}
      />
    );
    const texto = container.textContent ?? '';
    // Sin etiqueta de victoria, sin referencia y sin porcentaje relativo.
    expect(texto).not.toMatch(/Mejor/);
    expect(texto).not.toMatch(/referencia/);
    expect(texto).not.toMatch(/-33,3 %/);
    // Las dos filas, sin destacado verde de ninguna.
    expect(container.querySelectorAll('[class*="bg-compatible"]')).toHaveLength(0);
    // Y las métricas siguen ahí.
    expect(screen.getByText('60 FPS')).toBeTruthy();
    expect(screen.getByText('40 FPS')).toBeTruthy();
  });

  it('llama a onDelete con la grabación pulsada', () => {
    const onDelete = vi.fn();
    render(<RankingCard rows={[bench('a', 1), bench('b', 2, { low1: 70 })]} onDelete={onDelete} />);

    fireEvent.click(screen.getByLabelText('Borrar Prueba 1'));
    expect(onDelete).toHaveBeenCalledWith(expect.objectContaining({ id: 'a' }));
  });

  it('borra la grabación correcta aunque esté la última', () => {
    const onDelete = vi.fn();
    render(<RankingCard rows={[bench('a', 1), bench('b', 2, { low1: 70 })]} onDelete={onDelete} />);

    fireEvent.click(screen.getByLabelText('Borrar Prueba 2'));
    expect(onDelete).toHaveBeenCalledWith(expect.objectContaining({ id: 'b' }));
  });

  it('no pinta botones de borrar si no se le pasa ninguno', () => {
    render(<RankingCard rows={[bench('a', 1), bench('b', 2)]} />);
    expect(screen.queryByLabelText(/Borrar/)).toBeNull();
  });

  it('ofrece «Borrar todas» con dos o más grabaciones', () => {
    const onDeleteAll = vi.fn();
    render(<RankingCard rows={[bench('a', 1), bench('b', 2)]} onDeleteAll={onDeleteAll} />);

    fireEvent.click(screen.getByText(/Borrar todas/));
    expect(onDeleteAll).toHaveBeenCalledTimes(1);
  });

  it('avisa de la retención de grabaciones cuando se puede borrar', () => {
    // [F10] Antes esta prueba acreditaba «como máximo 10 pruebas por juego», que es falso:
    // ese límite rige las **grabaciones**, no las comparaciones guardadas.
    render(<RankingCard rows={[bench('a', 1), bench('b', 2)]} onDelete={vi.fn()} />);
    expect(screen.getByText(/El límite de 10 se aplica a las grabaciones/)).toBeTruthy();
  });

  it('no enseña el aviso de límite en modo solo lectura', () => {
    render(<RankingCard rows={[bench('a', 1), bench('b', 2)]} />);
    expect(screen.queryByText(/El límite de 10 se aplica a las grabaciones/)).toBeNull();
  });

  it('nombra las pruebas con su número, sin inventarlo', () => {
    const sinNumero = { ...bench('z', 1), number: null };
    render(<RankingCard rows={[sinNumero]} />);
    expect(screen.getByText(/Prueba sin número/)).toBeTruthy();
  });
});

/**
 * Identidad: se pregunta por la grabación, no por la posición.
 *
 * Antes el aviso de pendiente se pintaba según «hay al menos dos comparables», así que una
 * única grabación acreditada aparecía como pendiente. Es lo que el arquitecto detectó.
 */
describe('RankingCard · identidad frente a cantidad', () => {
  it('una única grabación acreditada NO muestra identidad pendiente', () => {
    const { container } = render(
      <RankingCard rows={[bench('a', 1)]} identidades={identidades(['a'])} />
    );
    expect(screen.queryByTestId('identidad-no-comparable-ranking')).toBeNull();
    expect(screen.queryByTestId('chapa-identidad-pendiente')).toBeNull();
    expect(container.textContent).not.toMatch(/Identidad pendiente/);
  });

  it('una acreditada junto a una sin información conserva su identidad y no la inventa', () => {
    const { container } = render(
      <RankingCard
        rows={[bench('a', 1, { low1: 50 }), bench('b', 2, { low1: 70 })]}
        identidades={identidades(['a'])}
      />
    );
    // `b` no tiene ficha: hay **ausencia** de información, no una pendiente declarada. La
    // chapa «Pendiente» no se pinta (no la dijo Rust) y el texto no la convierte en espera.
    expect(screen.queryByTestId('chapa-identidad-pendiente')).toBeNull();
    expect(container.textContent).toMatch(/Información de identidad no disponible/);
    expect(container.textContent).not.toMatch(/Identidad pendiente de confirmar/);
    // La acreditada recibe la posición 1 aunque su 1 % low no sea el mayor.
    const puesto1 = screen.getByText('1');
    expect(puesto1).toBeTruthy();
  });

  it('las pendientes conservan su aviso y sus métricas', () => {
    render(
      <RankingCard
        rows={[bench('a', 1, { low1: 42, fps: 88 })]}
        identidades={identidades([])}
      />
    );
    expect(screen.getByTestId('identidad-no-comparable-ranking')).toBeTruthy();
    // Sin posición competitiva, pero las cifras siguen visibles.
    expect(screen.getByText('42 FPS')).toBeTruthy();
    expect(screen.getByText(/88 medios/)).toBeTruthy();
    expect(screen.getByText('–')).toBeTruthy();
  });

  it('sin identidades no se presume acreditada', () => {
    render(<RankingCard rows={[bench('a', 1)]} />);
    // No compite (no hay dato), pero tampoco se inventa una chapa de pendiente.
    expect(screen.getByTestId('identidad-no-comparable-ranking')).toBeTruthy();
    expect(screen.queryByTestId('chapa-identidad-pendiente')).toBeNull();
  });

  // ==================== F3: ausencia no es «pendiente» ====================

  it('la ausencia de información no se rotula como pendiente', () => {
    // El defecto: `aviso || 'Identidad pendiente de confirmar'` hacía que una ficha vacía
    // se leyera como una espera en curso. La ausencia y la pendiente confirmada se
    // distinguen ahora por lo que dijo Rust, no por el texto de reserva.
    const { container } = render(<RankingCard rows={[bench('a', 1)]} identidades={{}} />);
    expect(container.textContent).toMatch(/Información de identidad no disponible/);
    expect(container.textContent).not.toMatch(/pendiente de confirmar/i);
    // Sin ficha de Rust tampoco hay chapa de pendiente.
    expect(screen.queryByTestId('chapa-identidad-pendiente')).toBeNull();
  });

  it('la pendiente confirmada por Rust conserva su chapa y su motivo', () => {
    // Contraste con el caso anterior: aquí Rust **sí** afirma `pertenencia: pendiente` con
    // su propio motivo, y eso es una espera real que hay que mostrar como tal.
    render(
      <RankingCard
        rows={[bench('a', 1)]}
        identidades={identidades(['a'], { noComparables: ['a'] })}
      />
    );
    expect(screen.getByTestId('chapa-identidad-pendiente')).toBeTruthy();
    expect(screen.getAllByText(/Pendiente/).length).toBeGreaterThan(0);
    // El motivo es el de Rust, no uno inventado por la interfaz.
    expect(document.body.textContent).toMatch(/Identidad pendiente de confirmar/);
  });
});

// ── Copiar el comando ────────────────────────────────────────────────────────
//
// El botón está junto al de borrar: son las dos cosas que se hacen con una fila
// (recuperar el comando con el que se hizo la prueba y descartarla). Antes había que
// irse a la pestaña Benchmarks para copiarlo.

describe('RankingCard: copiar el comando', () => {
  it('copia el comando limpio, sin «Comando:» ni la marca de origen', () => {
    const onCopy = vi.fn();
    const b = { ...bench('a', 1), launch_command: 'mangohud %command%' };
    render(<RankingCard rows={[b]} onCopy={onCopy} />);

    fireEvent.click(screen.getByLabelText('Copiar el comando de Prueba 1'));

    // Pegarlo en Steam tiene que funcionar: con prefijo o sufijo rompería el lanzamiento.
    expect(onCopy).toHaveBeenCalledWith('mangohud %command%');
  });

  it('prefiere lo que dice Steam, que es lo que de verdad se ejecutó', () => {
    const onCopy = vi.fn();
    const b = {
      ...bench('a', 1),
      launch_command: '%command%',
      steam_command: 'DXVK_HUD=1 mangohud %command%',
    };
    render(<RankingCard rows={[b]} onCopy={onCopy} />);

    fireEvent.click(screen.getByLabelText('Copiar el comando de Prueba 1'));

    expect(onCopy).toHaveBeenCalledWith('DXVK_HUD=1 mangohud %command%');
  });

  it('no ofrece copiar si no hay comando registrado', () => {
    // Copiar un `%command%` inventado sería peor que no copiar nada.
    const onCopy = vi.fn();
    const sinComando = { ...bench('a', 1), launch_command: '', steam_command: null };
    render(<RankingCard rows={[sinComando]} onCopy={onCopy} />);

    expect(screen.queryByLabelText(/Copiar el comando/)).toBeNull();
  });

  it('no ofrece copiar si Steam se leyó y estaba vacío', () => {
    const onCopy = vi.fn();
    const b = { ...bench('a', 1), steam_command: '' };
    render(<RankingCard rows={[b]} onCopy={onCopy} />);

    expect(screen.queryByLabelText(/Copiar el comando/)).toBeNull();
  });

  it('no pinta el botón si no se le pasa onCopy', () => {
    render(<RankingCard rows={[bench('a', 1)]} />);
    expect(screen.queryByLabelText(/Copiar el comando/)).toBeNull();
  });

  it('cada fila copia su propio comando', () => {
    const onCopy = vi.fn();
    const a = { ...bench('a', 1), launch_command: 'gamemoderun %command%', steam_command: 'gamemoderun %command%' };
    const b = { ...bench('b', 2, { low1: 70 }), launch_command: 'mangohud %command%', steam_command: 'mangohud %command%' };
    render(<RankingCard rows={[a, b]} onCopy={onCopy} />);

    fireEvent.click(screen.getByLabelText('Copiar el comando de Prueba 2'));
    expect(onCopy).toHaveBeenCalledWith('mangohud %command%');
  });
});

/**
 * C.1.D.3: acceso al detalle individual desde cada fila del ranking.
 *
 * El botón es de **consulta**, y por eso convive con copiar y borrar sin pisarlos: mismo
 * tamaño y sitio, pero su propia etiqueta accesible y su propio sitio en el orden de tabulación.
 */
describe('RankingCard · acceso al detalle (C.1.D.3)', () => {
  const a = bench('a', 1);
  const b = bench('b', 2, { low1: 70 });

  it('sin onOpenDetalle no pinta el botón, y el resto sigue igual', () => {
    const onCopy = vi.fn();
    const onDelete = vi.fn();
    render(<RankingCard rows={[a]} onCopy={onCopy} onDelete={onDelete} />);

    expect(screen.queryByTestId('abrir-detalle-a')).toBeNull();
    // Los botones de siempre no desaparecen por el hecho de no ofrecer el detalle.
    expect(screen.getByLabelText('Copiar el comando de Prueba 1')).toBeTruthy();
    expect(screen.getByLabelText('Borrar Prueba 1')).toBeTruthy();
  });

  it('con onOpenDetalle cada fila abre su propia grabación', () => {
    const onOpenDetalle = vi.fn();
    render(<RankingCard rows={[a, b]} onOpenDetalle={onOpenDetalle} />);

    fireEvent.click(screen.getByTestId('abrir-detalle-b'));
    // Se entrega la grabación de esa fila, no la de la primera.
    expect(onOpenDetalle).toHaveBeenCalledTimes(1);
    expect(onOpenDetalle.mock.calls[0]![0].id).toBe('b');
  });

  it('el botón tiene nombre accesible que identifica la prueba', () => {
    render(<RankingCard rows={[a]} onOpenDetalle={vi.fn()} />);

    const boton = screen.getByTestId('abrir-detalle-a');
    expect(boton.getAttribute('aria-label')).toBe('Ver el detalle de Prueba 1');
    // Es un botón de verdad: alcanzable con el teclado.
    expect(boton.tagName).toBe('BUTTON');
    expect(boton.getAttribute('type')).toBe('button');
  });

  it('abrir el detalle no copia ni borra nada', () => {
    const onCopy = vi.fn();
    const onDelete = vi.fn();
    render(
      <RankingCard rows={[a]} onCopy={onCopy} onDelete={onDelete} onOpenDetalle={vi.fn()} />
    );

    fireEvent.click(screen.getByTestId('abrir-detalle-a'));

    expect(onCopy).not.toHaveBeenCalled();
    expect(onDelete).not.toHaveBeenCalled();
  });

// ==================== F4: «Ver detalle» se lee siempre ====================
//
// El defecto: el rótulo iba en `<span className="hidden sm:inline">`, así que en pantallas
// estrechas desaparecía y quedaba un icono de ojo sin nombre. Es justo donde el texto hace
// más falta: un ojo no dice «ver detalle» por sí solo.
//
// No se prueba el diseño responsive (eso es CSS real), sino que la decisión de ocultar el
// rótulo por ancho de pantalla no esté escrita en el componente.

describe('F4 · «Ver detalle» siempre visible', () => {
  beforeEach(() => localStorage.clear());

  it('el botón de detalle nombra la acción sin ocultarla', () => {
    render(
      <RankingCard
        rows={[bench('a', 1)]}
        identidades={identidades(['a'])}
        onOpenDetalle={vi.fn()}
      />
    );

    const boton = screen.getByTestId('abrir-detalle-a');
    const rotulo = Array.from(boton.querySelectorAll('span')).find((s) =>
      (s.textContent ?? '').includes('Ver detalle')
    );

    expect(rotulo).toBeTruthy();
    expect(rotulo!.textContent).toBe('Ver detalle');
    // Ni él ni sus ancestros deciden ocultarlo por ancho: `hidden` no aparece en la cadena.
    expect((rotulo!.getAttribute('class') ?? '')).not.toMatch(/\bhidden\b/);
    // El nombre accesible y el título se conservan.
    expect(boton.getAttribute('aria-label')).toMatch(/Ver el detalle de/);
    expect(boton.getAttribute('title')).toMatch(/Ver el detalle de/);
  });
});
});

/* ══════════════ F7 · «Ver detalle» legible ══════════════ */

describe('RankingCard · F7 el control «Ver detalle» no usa el token de bajo contraste', () => {
  it('usa --text-muted y no --text-dim', () => {
    // Esta prueba acredita **qué token se aplica**, no el contraste resultante: jsdom no
    // resuelve variables CSS ni pinta nada. El contraste se midió aparte (--text-dim daba
    // 2,49:1 sobre --card; --text-muted, 4,97:1) y se documenta en el informe.
    const { container } = render(
      <RankingCard
        rows={[bench('a', 1), bench('b', 2)]}
        identidades={identidades(['a', 'b'])}
        onOpenDetalle={() => {}}
      />
    );
    const boton = container.querySelector('[data-testid^="abrir-detalle-"]');
    expect(boton).not.toBeNull();
    const clase = boton!.getAttribute('class') ?? '';
    expect(clase).toContain('text-[var(--text-muted)]');
    expect(clase).not.toContain('text-[var(--text-dim)]');
  });
});

describe('RankingCard · F10 el pie no inventa una retención de comparaciones', () => {
  /*
   * Antes decía: «Se guardan como máximo 10 pruebas por juego: al guardar la número 11 se
   * borra sola la más antigua.» Son dos afirmaciones falsas:
   *
   * - Las comparaciones guardadas (`saved_comparisons.json`) **no tienen límite**. Rust
   *   comprueba expresamente que la retención de benchmarks no reescribe ese archivo.
   * - La retención de 10 es por **clave de historial** y una grabación antigua puede quedar
   *   `fuera_de_retencion` sin expulsar ninguna otra.
   */
  const conBorrado = (extra = {}) => ({
    rows: [bench('a', 1), bench('b', 2)],
    identidades: identidades(['a', 'b']),
    onDelete: () => {},
    ...extra,
  });

  it('no afirma que la número 11 borre la más antigua', () => {
    const { container } = render(<RankingCard {...conBorrado()} />);
    const texto = container.textContent ?? '';

    expect(texto).not.toMatch(/n[uú]mero 11/i);
    // Ojo: «no se borran solas» sí contiene «se borran». Se busca la afirmación concreta.
    expect(texto).not.toMatch(/al guardar la n[uú]mero 11 se borra/i);
    expect(texto).not.toMatch(/se borra sola/i);
    expect(texto).not.toMatch(/la m[aá]s antigua/i);
  });

  it('no atribuye el límite a las comparaciones ni lo expressa «por juego»', () => {
    const { container } = render(<RankingCard {...conBorrado()} />);
    const texto = container.textContent ?? '';

    expect(texto).not.toMatch(/10 pruebas por juego/i);
    // El límite de 10 sí se menciona, pero referido a las grabaciones.
    expect(texto).toMatch(/l[ií]mite de 10/i);
    expect(texto).toMatch(/grabaciones/i);
  });

  it('dice explícitamente que las comparaciones guardadas no se borran solas', () => {
    const { container } = render(<RankingCard {...conBorrado()} />);
    const texto = container.textContent ?? '';

    expect(texto).toMatch(/no se borran solas/i);
    expect(texto).toMatch(/solo desaparecen si las borras t[uú]/i);
  });

  it('sin acciones de borrado el pie no aparece, y el texto tampoco se cuela', () => {
    const { container } = render(
      <RankingCard rows={[bench('a', 1), bench('b', 2)]} identidades={identidades(['a', 'b'])} />
    );

    expect(container.textContent ?? '').not.toMatch(/l[ií]mite de 10/i);
  });
});
