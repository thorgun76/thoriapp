import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { Pencil, Save, Trash2 } from 'lucide-react';
import { ConfirmDialog } from './ConfirmDialog';
import { useConfirm, useToast } from '../hooks/useConfirm';
import type { ConfirmRequest } from '../hooks/useConfirm';
import { ProveedorIdioma, useIdioma } from '../i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from '../i18n/idioma';
import { mensaje, resolverMensaje, type TextoPresentacion } from '../i18n/recursos';

afterEach(cleanup);

/**
 * Arnés mínimo con el par real `useConfirm` + `ConfirmDialog`.
 *
 * Escape y el cierre del cuadro son contrato de `useConfirm`, no del componente: sin el
 * hook no habría listener de teclado ni estado que cerrar.
 */
function Arnes({ peticion }: { peticion: ConfirmRequest }) {
  const { confirmState, ask, close } = useConfirm();
  return (
    <div>
      <button type="button" onClick={() => ask(peticion)}>
        abrir
      </button>
      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}
    </div>
  );
}

/** Cuadro de cambios con las tres acciones del contrato INC-01.E.2. */
function cuadroDeCambios(extra: Partial<ConfirmRequest> = {}): ConfirmRequest {
  return {
    title: 'Cambios sin guardar',
    message: 'Tienes cambios sin guardar.',
    confirmLabel: 'Seguir editando',
    variant: 'cambios',
    sinCancelar: true,
    sinConfirmar: true,
    accionesExtra: [
      { label: 'Descartar', icon: Trash2, onSelect: vi.fn() },
      { label: 'Seguir editando', icon: Pencil, autoFocus: true, onSelect: vi.fn() },
      { label: 'Guardar y continuar', icon: Save, onSelect: vi.fn() },
    ],
    ...extra,
  };
}

describe('ConfirmDialog', () => {
  it('pinta exactamente las tres acciones del cuadro de cambios, en orden y con su icono', () => {
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);

    const botones = Array.from(document.querySelectorAll('[role="dialog"] button'));
    expect(botones.map((b) => (b.textContent || '').trim())).toEqual([
      'Descartar',
      'Seguir editando',
      'Guardar y continuar',
    ]);
    // No hay «Cancelar» ni ningún botón por defecto duplicando una de las tres salidas.
    expect(botones.some((b) => (b.textContent || '').trim() === 'Cancelar')).toBe(false);

    // Cada icono es decorativo: no debe leerse como parte del nombre del botón.
    for (const b of botones) {
      const svg = b.querySelector('svg');
      expect(svg).toBeTruthy();
      expect(svg!.getAttribute('aria-hidden')).toBe('true');
    }
  });

  it('el foco inicial cae en la salida segura («Seguir editando»), nunca en descartar ni guardar', () => {
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);

    const activo = document.activeElement as HTMLElement | null;
    expect(activo).toBeTruthy();
    expect((activo!.textContent || '').trim()).toBe('Seguir editando');
  });

  it('en la variante de cambios los tres botones comparten el mismo trato visual', () => {
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);

    const botones = Array.from(document.querySelectorAll('[role="dialog"] button'));
    const clases = botones.map((b) => b.className);
    // Mismo fondo, texto/icono y disposición: el color no distingue la salida segura.
    for (const c of clases) {
      expect(c).toContain('bg-[var(--action)]');
      expect(c).toContain('text-[var(--action-fg)]');
      expect(c).toContain('hover:bg-[var(--action-hover)]');
      expect(c).toContain('w-full');
      expect(c.split(/\s+/)).toEqual(expect.arrayContaining([
        'min-w-0', 'min-h-[44px]', 'items-center', 'justify-center', 'text-center',
      ]));
      expect(c).not.toContain('md:w-auto');
    }
    // Ninguno lleva el rojo de peligro.
    expect(clases.some((c) => c.includes('--error'))).toBe(false);
    // Contrato de clases; la geometría real se valida en WebKitGTK.
    const fila = botones[0]!.parentElement!;
    expect(fila.className.split(/\s+/)).toEqual(expect.arrayContaining([
      'grid', 'grid-cols-1', 'md:grid-cols-3', 'items-stretch', 'gap-2',
    ]));
    expect(new Set(clases).size).toBe(1);
  });

  it('Escape y clic fuera ejecutan la salida segura sin elegir ninguna acción', () => {
    const onSelect = vi.fn();
    const onDismiss = vi.fn();
    const state = cuadroDeCambios({
      onDismiss,
      accionesExtra: [
        { label: 'Descartar', icon: Trash2, onSelect },
        { label: 'Seguir editando', icon: Pencil, autoFocus: true, onSelect: vi.fn() },
        { label: 'Guardar y continuar', icon: Save, onSelect: vi.fn() },
      ],
    });
    render(<Arnes peticion={state} />);
    fireEvent.click(screen.getByText('abrir'));
    expect(screen.getByText('Descartar')).toBeTruthy();

    // Escape: el hook cierra y avisa a la salida segura; ninguna acción se ejecuta.
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    expect(onDismiss).toHaveBeenCalledTimes(1);
    expect(onSelect).not.toHaveBeenCalled();

    // Clic fuera: misma salida segura, sin elegir ninguna acción.
    fireEvent.click(screen.getByText('abrir'));
    const velo = document.querySelector('.fixed.inset-0')!;
    fireEvent.click(velo);
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    expect(onDismiss).toHaveBeenCalledTimes(2);
    expect(onSelect).not.toHaveBeenCalled();
  });

  it('pulsar una acción cierra el cuadro y ejecuta **solo** esa acción, sin disparar la salida segura', () => {
    const onSelect = vi.fn();
    const onDismiss = vi.fn();
    const onClose = vi.fn();
    render(
      <ConfirmDialog
        state={cuadroDeCambios({
          onDismiss,
          accionesExtra: [
            { label: 'Descartar', icon: Trash2, onSelect },
            { label: 'Seguir editando', icon: Pencil, autoFocus: true, onSelect: vi.fn() },
            { label: 'Guardar y continuar', icon: Save, onSelect: vi.fn() },
          ],
        })}
        onClose={onClose}
      />
    );

    fireEvent.click(screen.getByText('Descartar'));
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(onDismiss).not.toHaveBeenCalled();
  });

  it('el diálogo ordinario de dos botones conserva su disposición y su rojo', () => {
    render(
      <ConfirmDialog
        state={{
          title: 'Borrar perfil',
          message: '¿Seguro?',
          confirmLabel: 'Borrar',
          tone: 'danger',
          onConfirm: vi.fn(),
        }}
        onClose={vi.fn()}
      />
    );

    const botones = Array.from(document.querySelectorAll('[role="dialog"] button'));
    expect(botones.map((b) => (b.textContent || '').trim())).toEqual(['Cancelar', 'Borrar']);
    // El botón destructivo mantiene el rojo de siempre.
    expect(botones[1]!.className).toContain('text-white');
    // La fila conserva el comportamiento de siempre, sin el cambio a columna de cambios.
    const fila = botones[0]!.parentElement!;
    expect(fila.className).toContain('flex-wrap');
    expect(fila.className).not.toContain('flex-col');
    expect(fila.className).not.toContain('grid-cols');
  });
});

/**
 * INC-01.G.8 · aislamiento del foco en `ConfirmDialog` (mecanismo compartido con
 * `SaveProfileModal` a través de `useTrampaDeFoco`).
 *
 * Pruebas de **contrato en jsdom**: se acredita el ciclo de Tab y la recuperación del
 * foco en el arnés que entiende este entorno. jsdom **no** implementa la navegación
 * nativa de Tab ni `inert`, así que aquí no se demuestra el comportamiento de WebKitGTK.
 */
describe('ConfirmDialog · INC-01.G.8 aislamiento del foco', () => {
  const dialogo = () => document.querySelector('[role="dialog"]') as HTMLElement;
  const activo = (): HTMLElement => document.activeElement as HTMLElement;
  const etiqueta = (): string => (activo()?.textContent || '').trim();

  /** Pulsa Tab (o Shift+Tab) sobre el documento y devuelve si se interceptó. */
  const pulsarTab = (shiftKey = false): boolean => {
    const evento = new KeyboardEvent('keydown', {
      key: 'Tab',
      shiftKey,
      bubbles: true,
      cancelable: true,
    });
    activo().dispatchEvent(evento);
    return evento.defaultPrevented;
  };

  it('ciclo completo hacia delante en la variante cambios: Descartar → Seguir editando → Guardar y continuar → Descartar', () => {
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);
    // Foco inicial seguro en «Seguir editando».
    expect(etiqueta()).toBe('Seguir editando');

    // Tab: Seguir editando → Guardar y continuar.
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Guardar y continuar');
    // Tab en el último: vuelve al primero (Descartar), no sale del diálogo.
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Descartar');
    // Tab: Descartar → Seguir editando.
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Seguir editando');

    // Todos los pasos quedan dentro del diálogo.
    expect(dialogo().contains(activo())).toBe(true);
  });

  it('ciclo completo hacia atrás: Guardar y continuar → Seguir editando → Descartar → Guardar y continuar', () => {
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);
    expect(etiqueta()).toBe('Seguir editando');

    // Shift+Tab: Seguir editando → Descartar.
    expect(pulsarTab(true)).toBe(true);
    expect(etiqueta()).toBe('Descartar');
    // Shift+Tab en el primero: vuelve al último (Guardar y continuar).
    expect(pulsarTab(true)).toBe(true);
    expect(etiqueta()).toBe('Guardar y continuar');
    // Shift+Tab: Guardar y continuar → Seguir editando.
    expect(pulsarTab(true)).toBe(true);
    expect(etiqueta()).toBe('Seguir editando');
    expect(dialogo().contains(activo())).toBe(true);
  });

  it('la confirmación ordinaria mantiene el ciclo entre sus dos botones', () => {
    const onConfirm = vi.fn();
    render(
      <ConfirmDialog
        state={{
          title: 'Eliminar perfil',
          message: '¿Seguro?',
          confirmLabel: 'Eliminar',
          onConfirm,
        }}
        onClose={vi.fn()}
      />
    );
    // Foco inicial seguro en Cancelar (no en el botón destructivo).
    expect(etiqueta()).toBe('Cancelar');

    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Eliminar');
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Cancelar');
    expect(pulsarTab(true)).toBe(true);
    expect(etiqueta()).toBe('Eliminar');
    expect(dialogo().contains(activo())).toBe(true);
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it('la confirmación destructiva enfoca primero la salida segura y no el botón rojo', () => {
    render(
      <ConfirmDialog
        state={{
          title: 'Borrar las grabaciones',
          message: 'Esta acción no se puede deshacer.',
          confirmLabel: 'Borrar todas',
          tone: 'danger',
          onConfirm: vi.fn(),
        }}
        onClose={vi.fn()}
      />
    );
    // El foco inicial está en Cancelar, no en el botón destructivo.
    expect(etiqueta()).toBe('Cancelar');
    // Tras un Tab queda en el destructivo, pero exigiendo un Tab explícito.
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Borrar todas');
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Cancelar');
  });

  it('la confirmación con input cicla por input, Cancelar y confirmar, y Enter sigue disparando onSubmit', () => {
    const onSubmit = vi.fn();
    const onClose = vi.fn();
    render(
      <ConfirmDialog
        state={{
          title: 'Exportar perfil',
          message: 'Escribe la ruta del archivo.',
          confirmLabel: 'Exportar',
          tone: 'primary',
          input: { label: 'Ruta del archivo', defaultValue: '~/a.json', onSubmit },
        }}
        onClose={onClose}
      />
    );
    const input = document.querySelector('input') as HTMLInputElement;
    // Foco inicial en el input.
    expect(document.activeElement).toBe(input);

    // Enter dentro del input llama a la confirmación (contrato existente del cuadro).
    fireEvent.keyDown(input, { key: 'Enter' });
    expect(onSubmit).toHaveBeenCalledWith('~/a.json');
    expect(onClose).toHaveBeenCalledTimes(1);

    // Tab recorre input → Cancelar → Exportar → input (volver a montar).
    cleanup();
    render(
      <ConfirmDialog
        state={{
          title: 'Exportar perfil',
          message: 'Escribe la ruta del archivo.',
          confirmLabel: 'Exportar',
          tone: 'primary',
          input: { label: 'Ruta del archivo', defaultValue: '~/a.json', onSubmit: vi.fn() },
        }}
        onClose={vi.fn()}
      />
    );
    const input2 = document.querySelector('input') as HTMLInputElement;
    expect(document.activeElement).toBe(input2);
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Cancelar');
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Exportar');
    expect(pulsarTab()).toBe(true);
    expect(document.activeElement).toBe(input2);
  });

  it('un botón realmente deshabilitado queda fuera del ciclo de Tab', () => {
    // No hay prop `disabled` en `ConfirmRequest`: el botón se deshabilita en el DOM real
    // de la misma forma que lo haría el diálogo (atributo `disabled` del control).
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);
    const botonGuardar = screen.getByText('Guardar y continuar') as HTMLButtonElement;
    botonGuardar.disabled = true;

    expect(etiqueta()).toBe('Seguir editando');
    // Tab no debe entrar en el botón deshabilitado: salta al primero (Descartar).
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Descartar');
    // Y desde Descartar, Tab vuelve a Seguir editando (el deshabilitado sigue fuera).
    expect(pulsarTab()).toBe(true);
    expect(etiqueta()).toBe('Seguir editando');
  });

  it('si el foco escapa a un control externo, vuelve al diálogo', () => {
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);
    expect(etiqueta()).toBe('Seguir editando');

    const fuera = document.createElement('button');
    fuera.textContent = 'Mi biblioteca';
    document.body.appendChild(fuera);
    fuera.focus();
    // El `focusin` del enfoque externo dispara la recuperación al primer control.
    expect(dialogo().contains(document.activeElement!)).toBe(true);
    expect(etiqueta()).toBe('Descartar');
    fuera.remove();
  });

  it('tras el desmontaje, el listener de `focusin` se limpia y no recupera el foco', () => {
    const fuera = document.createElement('button');
    fuera.textContent = 'Mi biblioteca';
    document.body.appendChild(fuera);

    const { unmount } = render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);
    unmount();

    fuera.focus();
    expect(document.activeElement).toBe(fuera);
    fuera.remove();
  });

  it('los contratos de cierre (Escape y clic fuera) siguen ejecutando la salida segura sin elegir acción', () => {
    const onDismiss = vi.fn();
    const estado = cuadroDeCambios({ onDismiss });
    render(<Arnes peticion={estado} />);
    fireEvent.click(screen.getByText('abrir'));
    expect(dialogo()).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });

  it('no roba el foco a otro diálogo legítimamente activo (contrato unitario, no coexistencia real acreditada)', () => {
    // Contrato unitario del hook: si el foco está dentro de un `[role="dialog"]` distinto,
    // el `focusin` de ConfirmDialog no se lo quita. En producción la coexistencia de dos
    // diálogos no está acreditada: cada consumidor monta un único `ConfirmDialog` a la vez.
    render(<ConfirmDialog state={cuadroDeCambios()} onClose={vi.fn()} />);
    expect(etiqueta()).toBe('Seguir editando');

    const otro = document.createElement('div');
    otro.setAttribute('role', 'dialog');
    const botonOtro = document.createElement('button');
    botonOtro.textContent = 'Seguir editando';
    otro.appendChild(botonOtro);
    document.body.appendChild(otro);

    botonOtro.focus();
    // El foco se queda en el otro diálogo; no se recupera hacia ConfirmDialog.
    expect(document.activeElement).toBe(botonOtro);
    otro.remove();
  });
});


describe('8.E.2.A.3.1 · confirmaciones reactivas', () => {
  let originalLang: string;
  let originalPreference: string | null;
  beforeEach(() => { originalLang = document.documentElement.lang; originalPreference = localStorage.getItem(LANGUAGE_STORAGE_KEY); });
  afterEach(() => {
    if (originalPreference === null) localStorage.removeItem(LANGUAGE_STORAGE_KEY);
    else localStorage.setItem(LANGUAGE_STORAGE_KEY, originalPreference);
    document.documentElement.lang = originalLang;
  });
  function Dialogo({ state, onClose }: { state: ConfirmRequest; onClose: () => void }) {
    const { t } = useIdioma();
    return <ConfirmDialog state={state} onClose={onClose} t={t} />;
  }
  it('conserva foco, nodos y acciones al traducir un cuadro activo', () => {
    const store = createLanguageStore();
    store.setPreference('es');
    const onClose = vi.fn();
    const onSelect = vi.fn();
    const state = cuadroDeCambios({ title: mensaje('gameNav.unsaved'),
      message: mensaje('confirm.unsavedWithProfile'),
      accionesExtra: [{ label: mensaje('common.keepEditing'), autoFocus: true, onSelect }] });
    render(<ProveedorIdioma store={store}><Dialogo state={state} onClose={onClose} /></ProveedorIdioma>);
    const boton = screen.getByRole('button', { name: 'Seguir editando' });
    const dialogo = screen.getByRole('dialog');
    expect(document.activeElement).toBe(boton);
    act(() => store.setPreference('en'));
    expect(screen.getByRole('dialog')).toBe(dialogo);
    expect(screen.getByRole('button', { name: 'Keep editing' })).toBe(boton);
    expect(screen.getByRole('heading', { name: 'Unsaved changes' })).toBeTruthy();
    expect(document.activeElement).toBe(boton);
    expect(onClose).not.toHaveBeenCalled();
    expect(onSelect).not.toHaveBeenCalled();
    fireEvent.click(boton);
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(onSelect).toHaveBeenCalledTimes(1);
  });
  it('conserva el valor introducido, el nombre original y la acción de exportación', () => {
    const store = createLanguageStore();
    store.setPreference('es');
    const onSubmit = vi.fn();
    const onClose = vi.fn();
    const state: ConfirmRequest = { title: mensaje('confirm.exportProfile'),
      message: mensaje('confirm.exportProfileMessage', { name: 'Perfil {name}' }),
      confirmLabel: mensaje('common.export'), input: { label: mensaje('common.filePath'),
        defaultValue: '~/Descargas/original.json', onSubmit } };
    render(<ProveedorIdioma store={store}><Dialogo state={state} onClose={onClose} /></ProveedorIdioma>);
    const input = screen.getByRole('textbox', { name: 'Ruta del archivo' }) as HTMLInputElement;
    fireEvent.change(input, { target: { value: '~/Descargas/nuevo.json' } });
    input.focus();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('textbox', { name: 'File path' })).toBe(input);
    expect(input.value).toBe('~/Descargas/nuevo.json');
    expect(document.activeElement).toBe(input);
    expect(screen.getByText('«Perfil {name}» will be saved to a .json file in your home directory.')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Cancel' })).toBeTruthy();
    expect(onSubmit).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { name: 'Export' }));
    expect(onSubmit).toHaveBeenCalledTimes(1);
    expect(onSubmit).toHaveBeenCalledWith('~/Descargas/nuevo.json');
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});


describe('8.E.2.A.3.2 · avisos temporales del hook compartido', () => {
  let originalLang: string;
  let originalPreference: string | null;
  beforeEach(() => {
    originalLang = document.documentElement.lang;
    originalPreference = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    vi.useFakeTimers();
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    if (originalPreference === null) localStorage.removeItem(LANGUAGE_STORAGE_KEY);
    else localStorage.setItem(LANGUAGE_STORAGE_KEY, originalPreference);
    document.documentElement.lang = originalLang;
  });
  function Avisos() {
    const { t } = useIdioma();
    const { toast, setToast } = useToast<TextoPresentacion>(3500);
    return <>
      <button onClick={() => setToast(mensaje('toast.commandCopied', { command: 'MANGOHUD=1 {command} %command%' }))}>emitir</button>
      <button onClick={() => setToast(mensaje('toast.commandCopied', { command: 'otro %command%' }))}>otro</button>
      <button onClick={() => setToast('Diagnóstico original {detail}')}>original</button>
      <button onClick={() => setToast(null)}>limpiar</button>
      {toast && <p data-testid="aviso">{resolverMensaje(toast, t)}</p>}
    </>;
  }
  function avanzar(ms: number) { act(() => { vi.advanceTimersByTime(ms); }); }
  it('cambia ES/EN/ES y deduplica el mismo aviso sin extender sus 3500 ms', () => {
    const store = createLanguageStore();
    store.setPreference('es');
    render(<ProveedorIdioma store={store}><Avisos /></ProveedorIdioma>);
    fireEvent.click(screen.getByText('emitir'));
    const aviso = screen.getByText('Comando copiado: MANGOHUD=1 {command} %command%');
    avanzar(1200);
    act(() => store.setPreference('en'));
    expect(screen.getByText('Command copied: MANGOHUD=1 {command} %command%')).toBe(aviso);
    avanzar(900);
    fireEvent.click(screen.getByText('emitir'));
    act(() => store.setPreference('es'));
    expect(screen.getByTestId('aviso')).toBe(aviso);
    expect(aviso.textContent).toBe('Comando copiado: MANGOHUD=1 {command} %command%');
    avanzar(1399);
    expect(screen.getByTestId('aviso')).toBe(aviso);
    avanzar(1);
    expect(screen.queryByTestId('aviso')).toBeNull();
  });
  it('un aviso distinto reemplaza el anterior; las cadenas originales no se reinterpretan', () => {
    const store = createLanguageStore();
    store.setPreference('en');
    render(<ProveedorIdioma store={store}><Avisos /></ProveedorIdioma>);
    fireEvent.click(screen.getByText('emitir'));
    avanzar(3000);
    fireEvent.click(screen.getByText('otro'));
    avanzar(501);
    expect(screen.getByTestId('aviso').textContent).toBe('Command copied: otro %command%');
    fireEvent.click(screen.getByText('original'));
    const original = screen.getByText('Diagnóstico original {detail}');
    avanzar(2500);
    act(() => store.setPreference('es'));
    fireEvent.click(screen.getByText('original'));
    expect(screen.getByTestId('aviso')).toBe(original);
    avanzar(999);
    expect(screen.getByTestId('aviso')).toBe(original);
    avanzar(1);
    expect(screen.queryByTestId('aviso')).toBeNull();
    fireEvent.click(screen.getByText('emitir'));
    fireEvent.click(screen.getByText('limpiar'));
    expect(screen.queryByTestId('aviso')).toBeNull();
    avanzar(3500);
    expect(screen.queryByTestId('aviso')).toBeNull();
  });
});
