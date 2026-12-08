import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen, fireEvent } from '@testing-library/react';

import { TarjetaAjuste } from './TarjetaAjuste';
import type { EstadoAjuste } from '../lib/motorComando';
import type { Param } from '../lib/types';

afterEach(cleanup);

const PARAM = {
  title: 'MangoHud',
  value: 'mangohud',
  kind: 'wrapper',
  why: 'Muestra FPS y temperaturas.',
  impact: 'medio',
} as unknown as Param;

/** Estado del motor para un caso, con los campos que ese caso necesita. */
function estado(estado: string): EstadoAjuste {
  return { indice: 0, estado } as EstadoAjuste;
}

function pintar(props: Partial<Parameters<typeof TarjetaAjuste>[0]> = {}) {
  const onCambiar = vi.fn();
  const { container } = render(
    <TarjetaAjuste
      param={PARAM}
      indice={0}
      estado={estado('inactivo')}
      encendido={false}
      accionable
      pendiente={false}
      onCambiar={onCambiar}
      {...props}
    />,
  );
  return { onCambiar, container };
}

describe('TarjetaAjuste', () => {
  it('enseña el nombre arriba y el texto que va al comando aparte', () => {
    // «MangoHud» y `mangohud` son cosas distintas: una se lee, la otra se ejecuta.
    pintar();

    expect(screen.getByText('MangoHud')).toBeTruthy();
    expect(screen.getByText('mangohud')).toBeTruthy();
    expect(screen.getByText('envoltorio')).toBeTruthy();
  });

  it('el estado va escrito, no solo en color', () => {
    pintar();
    expect(screen.getByText(/desactivado/i)).toBeTruthy();
  });

  it('un ajuste activo se anuncia como activo en el interruptor', () => {
    pintar({ estado: estado('activo'), encendido: true });

    const sw = screen.getByRole("switch");
    expect(sw.getAttribute('aria-checked')).toBe('true');
  });

  it('parcial se marca como «mixed», no como apagado', () => {
    // Pintarlo apagado invitaría a pulsar creyendo que se quita del todo.
    pintar({ estado: estado('parcial'), encendido: true });

    expect(screen.getByRole("switch").getAttribute('aria-checked')).toBe(
      'mixed',
    );
    expect(screen.getByText(/parcial|en parte/i)).toBeTruthy();
  });

  it('pulsar pide el cambio con el índice del ajuste', () => {
    const { onCambiar } = pintar();

    fireEvent.click(screen.getByRole("switch"));

    expect(onCambiar).toHaveBeenCalledWith(0, true);
  });

  it('ambiguo no deja pulsar: el motor no sabe cuál de los dos es', () => {
    const { onCambiar } = pintar({ estado: estado('ambiguo'), accionable: false });

    const sw = screen.getByRole("switch");
    expect((sw as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(sw);
    expect(onCambiar).not.toHaveBeenCalled();
  });

  it('parcial, ambiguo y conflicto ofrecen la explicación', () => {
    for (const caso of ['parcial', 'ambiguo', 'conflicto']) {
      const onExplicar = vi.fn();
      pintar({ estado: estado(caso), encendido: caso === 'parcial', onExplicar });

      fireEvent.click(screen.getByRole('button', { name: 'ver' }));
      expect(onExplicar).toHaveBeenCalledWith(0);
      cleanup();
    }
  });

  it('mientras se aplica, la tarjeta está ocupada pero no bloqueada', () => {
    // Bloquearla haría que un clic rápido se perdiera; el motor ya encola en orden.
    pintar({ pendiente: true });

    const tarjeta = screen.getByRole("switch").closest('[aria-busy]');
    expect(tarjeta?.getAttribute('aria-busy')).toBe('true');
  });

  it('dice por qué no aplica en vez de quedarse en gris', () => {
    pintar({ requisito: 'Necesita una GPU AMD', accionable: false, estado: estado('ambiguo') });

    expect(screen.getByText('Necesita una GPU AMD')).toBeTruthy();
  });

  it('conserva el aviso de seguridad del catálogo', () => {
    pintar({ param: { ...PARAM, warn: 'Puede bajar el rendimiento.' } as Param });

    expect(screen.getByText('Puede bajar el rendimiento.')).toBeTruthy();
  });

  it('sin análisis todavía, se pinta como inactivo sin romperse', () => {
    pintar({ estado: null });

    expect(screen.getByText('MangoHud')).toBeTruthy();
    expect(screen.getByRole("switch")).toBeTruthy();
  });
});

describe('TarjetaAjuste: sin pestañeo', () => {
  const base = {
    param: {
      kind: 'env',
      value: 'A=1',
      title: 'Ajuste',
      why: 'Por qué',
      impact: 'medio',
      requires: [],
      default_on: false,
      evidence: 'heuristica',
      proton_only: false,
    },
    indice: 0,
    estado: { indice: 0, valor: 'A=1', kind: 'env', estado: 'inactivo' as const },
    encendido: false,
    accionable: true,
    onCambiar: () => {},
  };

  it('con una operación en vuelo el toggle no se deshabilita', () => {
    // Deshabilitarlo pintaba `opacity-50` y hacía parpadear todas las tarjetas.
    const { container } = render(<TarjetaAjuste {...base} pendiente />);

    const toggle = container.querySelector('[role="switch"]') as HTMLButtonElement;
    expect(toggle.disabled).toBe(false);
  });

  it('no hay ningún punto morado junto al toggle', () => {
    // Lo hubo: aparecía a la izquierda del interruptor en cada activación y, al no
    // reservar su ancho, desplazaba el toggle unos píxeles.
    const { container } = render(<TarjetaAjuste {...base} pendiente />);

    expect(container.querySelector('.animate-latido')).toBeNull();
    // El único interruptor de la tarjeta es el de siempre: no hay punto añadido.
    expect(container.querySelectorAll('[role="switch"]')).toHaveLength(1);
  });

  it('el toggle no se desplaza al pasar de inactivo a activo', () => {
    // Propiedad: el bloque del toggle tiene que ser el mismo antes y después, o el
    // interruptor se mueve bajo el cursor al pulsarlo.
    const { container: apagado } = render(<TarjetaAjuste {...base} pendiente={false} />);
    const claseApagado = apagado.querySelector('[role="switch"]')!.parentElement!.className;

    cleanup();
    const { container: encendido } = render(
      <TarjetaAjuste {...base} pendiente={false} encendido estado={{ ...base.estado, estado: 'activo' }} />
    );
    const claseEncendido = encendido.querySelector('[role="switch"]')!.parentElement!.className;

    expect(claseEncendido).toBe(claseApagado);
  });
});

describe('TarjetaAjuste: título y valor técnico', () => {
  // Las recomendaciones de hardware llegan como `Param` sintético con
  // `title === value` (`paramSintetico(rec.parameter, rec.parameter, …)`), así que la
  // tarjeta repetía el mismo texto en el `h5` y en el `code`. Se pinta una vez.
  const conTitulo = (title: string) =>
    ({ ...PARAM, title, value: 'AMD_VULKAN_ICD=RADV', kind: 'env' }) as unknown as Param;

  it('con el título idéntico al valor, no lo repite en el elemento técnico', () => {
    const { container } = pintar({ param: conTitulo('AMD_VULKAN_ICD=RADV') });

    expect(screen.getByText('AMD_VULKAN_ICD=RADV')).toBeTruthy();
    // Una sola aparición del valor: no queda un `code` con la misma cadena.
    const codes = Array.from(container.querySelectorAll('code')).map((c) => c.textContent);
    expect(codes).not.toContain('AMD_VULKAN_ICD=RADV');
  });

  it('con el título distinto del valor, enseña los dos', () => {
    const { container } = pintar({ param: conTitulo('Fuerza el driver RADV') });

    expect(screen.getByText('Fuerza el driver RADV')).toBeTruthy();
    const codes = Array.from(container.querySelectorAll('code')).map((c) => c.textContent);
    expect(codes).toContain('AMD_VULKAN_ICD=RADV');
  });

  it('con el título vacío, cae al valor y tampoco lo repite', () => {
    const { container } = pintar({ param: conTitulo('') });

    expect(screen.getByText('AMD_VULKAN_ICD=RADV')).toBeTruthy();
    const codes = Array.from(container.querySelectorAll('code')).map((c) => c.textContent);
    expect(codes).not.toContain('AMD_VULKAN_ICD=RADV');
  });

  it('conserva la clasificación de la pieza aunque no repita el valor', () => {
    pintar({ param: conTitulo('AMD_VULKAN_ICD=RADV') });
    expect(screen.getByText('variable')).toBeTruthy();
  });

  it('conserva estado y descripción', () => {
    pintar({
      param: { ...conTitulo('AMD_VULKAN_ICD=RADV'), why: 'Fuerza RADV en lugar de AMDVLK.' } as Param,
      estado: estado('activo'),
      encendido: true,
    });

    expect(screen.getByText(/activo/i)).toBeTruthy();
    expect(screen.getByText('Fuerza RADV en lugar de AMDVLK.')).toBeTruthy();
  });

  it('conserva advertencias y el control', () => {
    pintar({
      param: {
        ...conTitulo('AMD_VULKAN_ICD=RADV'),
        warn: 'Cuidado: puede romper este juego.',
      } as Param,
    });

    expect(screen.getByText('Cuidado: puede romper este juego.')).toBeTruthy();
    expect(screen.getByRole('switch')).toBeTruthy();
  });
});

// ==================== UX-03: compactación de la tarjeta ====================
//
// Estas pruebas son **estructurales**: comprueban qué se pinta y en qué contenedor,
// no el aspecto. jsdom no aplica CSS, así que el ajuste de líneas, el centrado real
// del interruptor y la ausencia de desbordamiento solo se acreditan en WebKitGTK.

describe('TarjetaAjuste: UX-03, una sola fila de chips', () => {
  it('el chip de tipo vive en la primera línea, junto al nombre y el estado', () => {
    const { container } = pintar();
    const chip = screen.getByText('envoltorio');
    const primeraLinea = container.querySelector('.flex.flex-wrap.items-center');
    expect(primeraLinea).toBeTruthy();
    expect(primeraLinea!.contains(chip)).toBe(true);
    // El nombre está en la misma línea que el chip.
    expect(primeraLinea!.contains(screen.getByText('MangoHud'))).toBe(true);
  });

  it('el valor técnico va en su propia línea cuando difiere del nombre', () => {
    const { container } = pintar();
    const code = container.querySelector('code');
    expect(code?.textContent).toBe('mangohud');
    // Fuera de la fila de chips: es un bloque hermano, no un hijo del flex.
    const primeraLinea = container.querySelector('.flex.flex-wrap.items-center')!;
    expect(primeraLinea.contains(code)).toBe(false);
  });

  it('no duplica el valor cuando el título ya es el valor', () => {
    const { container } = pintar({
      param: { ...PARAM, title: 'mangohud', value: 'mangohud' } as Param,
    });
    expect(container.querySelector('code')).toBeNull();
  });

  it('sin valor que repetir no queda una fila vacía de chip de tipo', () => {
    // El caso que reportó el usuario: título == valor, así que no hay `code`. Antes
    // el chip de tipo se quedaba solo en su propia línea.
    const { container } = pintar({
      param: { ...PARAM, title: 'AMD_VULKAN_ICD=RADV', value: 'AMD_VULKAN_ICD=RADV' } as Param,
    });
    expect(container.querySelector('code')).toBeNull();
    const chip = screen.getByText('envoltorio');
    expect(chip.closest('.flex.flex-wrap.items-center')).toBeTruthy();
  });

  it('la descripción no lleva recorte artificial', () => {
    pintar({ param: { ...PARAM, why: 'Una explicación larga que debe leerse entera.' } as Param });
    const p = screen.getByText('Una explicación larga que debe leerse entera.');
    expect(p.className).not.toContain('line-clamp');
  });

  it('las advertencias y la clase se conservan', () => {
    pintar({
      param: { ...PARAM, impact: 'evitar', warn: 'Puede romper el arranque.' } as Param,
    });
    expect(screen.getByText('Riesgo')).toBeTruthy();
    expect(screen.getByText('Puede romper el arranque.')).toBeTruthy();
  });

  it('un tipo no acreditado no se presenta como clasificación', () => {
    // Las recomendaciones sintéticas pasan `tipoAcreditado={false}`: su `kind` lo
    // deriva el cliente del texto, no lo lee del catálogo.
    const { container } = pintar({
      param: { ...PARAM, kind: 'env', title: 'NTSYNC', value: 'NTSYNC=1' } as Param,
      tipoAcreditado: false,
    });
    expect(screen.queryByText('variable')).toBeNull();
    // Los datos originales siguen intactos y visibles.
    expect(container.querySelector('code')?.textContent).toBe('NTSYNC=1');
    expect(screen.getByText('NTSYNC')).toBeTruthy();
  });

  it('un tipo acreditado sí se etiqueta', () => {
    pintar({ param: { ...PARAM, kind: 'env', title: 'HUD', value: 'DXVK_HUD=1' } as Param });
    expect(screen.getByText('variable')).toBeTruthy();
  });

  it('no pinta el fallback genérico «ajuste»', () => {
    // `config` no tiene nombre propio en TIPO_PIEZA: antes caía a un chip «ajuste»
    // que no distinguía nada y ocupaba una línea propia.
    pintar({ param: { ...PARAM, kind: 'config', title: 'Usa FSR', value: 'Usa FSR' } as Param });
    expect(screen.queryByText('ajuste')).toBeNull();
  });

  it('el interruptor sigue siendo el único control y conserva su callback', () => {
    const { onCambiar } = pintar();
    const toggle = screen.getByRole('switch');
    fireEvent.click(toggle);
    expect(onCambiar).toHaveBeenCalledWith(0, true);
  });
});

// ==================== UX-06: el valor técnico se lee ====================
//
// Comprobaciones estructurales: jsdom no aplica CSS, así que el color real se acredita
// en la validación visual. Aquí se verifica que la declaración es la acordada.

describe('TarjetaAjuste: valor técnico destacado (UX-06)', () => {
  const conValor = (title: string, value: string) =>
    pintar({ param: { ...PARAM, title, value } });

  it('el valor usa el token semántico y no el gris atenuado', () => {
    const code = conValor('MangoHud', 'mangohud').container.querySelector('code') as HTMLElement;
    expect(code.className).toContain('text-[var(--text-code)]');
    expect(code.className).not.toContain('text-[var(--text-dim)]');
  });

  it('mantiene monoespaciada, 12 px y peso normal', () => {
    const code = conValor('MangoHud', 'mangohud').container.querySelector('code') as HTMLElement;
    expect(code.className).toContain('font-mono');
    // 12 px por la escala del sistema, no un `text-[11px]` suelto.
    expect(code.className).toContain('text-xs');
    expect(code.className).not.toContain('text-[11px]');
    expect(code.className).toContain('font-normal');
    expect(code.className).not.toMatch(/font-(medium|semibold|bold)/);
  });

  it('no añade adornos: ni fondo, ni borde, ni botón de copia', () => {
    const { container } = conValor('MangoHud', 'mangohud');
    const code = container.querySelector('code') as HTMLElement;
    expect(code.className).not.toMatch(/\bbg-/);
    expect(code.className).not.toMatch(/\bborder\b/);
    expect(container.querySelector('button[aria-label*="opiar"]')).toBeNull();
  });

  it('el valor se enseña cuando difiere del título', () => {
    const code = conValor('Wayland', 'PROTON_ENABLE_WAYLAND=1').container.querySelector('code') as HTMLElement;
    expect(code.textContent).toBe('PROTON_ENABLE_WAYLAND=1');
  });

  it('no duplica el valor cuando coincide con el título', () => {
    const { container } = conValor('game-performance', 'game-performance');
    expect(container.querySelector('code')).toBeNull();
  });

  it('el resto de la información no cambia de color', () => {
    const { container } = conValor('Wayland', 'PROTON_ENABLE_WAYLAND=1');
    const h5 = container.querySelector('h5') as HTMLElement;
    expect(h5.className).not.toContain('text-[var(--text-code)]');
    // El token aparece exactamente una vez: solo en el `<code>`.
    expect(container.innerHTML.split('--text-code').length - 1).toBe(1);
  });
});
