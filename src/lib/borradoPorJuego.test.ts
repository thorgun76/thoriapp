import { describe, expect, it } from 'vitest';
import { mensajeBorradoPorJuego } from './borradoPorJuego';
import type { Benchmark, IdentidadParaFicha } from './types';

/** Grabación mínima: solo lo que la composición del texto necesita. */
function bench(id: string, number: number, game_name = '7 Days to Die'): Benchmark {
  return { id, game_name, number } as Benchmark;
}

function ident(
  pertenencia: IdentidadParaFicha['pertenencia'],
): IdentidadParaFicha {
  return {
    pertenencia,
    se_muestra: true,
    comparable: pertenencia === 'acreditada' || pertenencia === 'por_nombre',
    aviso: '',
    explicacion: '',
  };
}

describe('mensajeBorradoPorJuego', () => {
  it('nombra la grabación pendiente que el motor conserva', () => {
    const texto = mensajeBorradoPorJuego(
      '7 Days to Die',
      [bench('a', 1), bench('b', 2), bench('c', 5)],
      { a: ident('pendiente'), b: ident('acreditada'), c: ident('acreditada') },
    );

    expect(texto).toContain('Prueba 1 se conservará porque su identidad está pendiente');
    // Lo que de verdad borra: el criterio, no un recuento del historial.
    expect(texto).toContain('cuya pertenencia a este juego esté acreditada');
    // El alcance se nombra con el juego que se está borrando.
    expect(texto).toContain('7 Days to Die');
  });

  it('nunca anuncia una cantidad de grabaciones', () => {
    // El motor decide el número aplicando su predicado; el frontend no puede reproducirlo
    // (le falta el AppID efectivo de cada grabación). Prometer cantidades fue el defecto.
    const texto = mensajeBorradoPorJuego(
      '7 Days to Die',
      [bench('a', 1), bench('b', 2), bench('c', 5)],
      { a: ident('pendiente'), b: ident('acreditada'), c: ident('acreditada') },
    );

    expect(texto).not.toMatch(/\b[2-9]\d*\s+grabaciones\b/);
    expect(texto).not.toContain('Se eliminarán las 3');
  });

  it('informa de que las comparaciones y los otros juegos se conservan', () => {
    const texto = mensajeBorradoPorJuego('Palworld', [bench('a', 1)], {
      a: ident('acreditada'),
    });

    expect(texto).toContain('«Comparaciones» se conservan');
    expect(texto).toContain('otros juegos');
  });

  it('con todo acreditado no menciona ninguna conservación por identidad', () => {
    const texto = mensajeBorradoPorJuego('Palworld', [bench('a', 1), bench('b', 2)], {
      a: ident('acreditada'),
      b: ident('por_nombre'),
    });

    // `por_nombre` **sí** entra en el borrado: no puede anunciarse como conservada.
    expect(texto).not.toContain('identidad está pendiente');
    expect(texto).not.toContain('se conservará');
  });

  it('usa plural correcto con varias pendientes', () => {
    const texto = mensajeBorradoPorJuego(
      'Palworld',
      [bench('a', 1), bench('b', 2), bench('c', 3)],
      { a: ident('pendiente'), b: ident('pendiente'), c: ident('acreditada') },
    );

    expect(texto).toContain('Se conservarán Prueba 1 y 1 más');
  });

  it('sin identidad resuelta no supone pendiente ni conservada', () => {
    // Si la consulta falla, el mapa llega vacío: no se inventa nada.
    const texto = mensajeBorradoPorJuego('Palworld', [bench('a', 1)], {});

    expect(texto).not.toContain('pendiente');
    expect(texto).toContain('cuya pertenencia a este juego esté acreditada');
  });
});
