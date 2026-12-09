import type { Hardware } from '../lib/types';
import type { PerfilesDelJuegoProps } from './PerfilesDelJuego';
import { PerfilesDelJuego } from './PerfilesDelJuego';

interface GameSidebarProps {
  hardware: Hardware | null;
  /**
   * Perfiles de este juego. Va **arriba** de todo: es lo primero con lo que se interactúa
   * al abrir un juego que ya tiene configuraciones guardadas.
   */
  perfiles: Omit<PerfilesDelJuegoProps, 'onGestionar'> & { onGestionar: () => void };
  /** Ya no se pinta: «Pruebas del juego» lleva a Benchmarks con el juego abierto. */
  onMeasurePerformance?: () => void;
  /**
   * Abre la ventana con el historial de pruebas **de este juego**.
   *
   * Es la única acción rápida. Antes había también «Medir y comparar», que abría
   * Benchmarks: la ventana nueva ya tiene su propio botón para eso, así que dos botones
   * para lo mismo sobraban.
   */
}

/**
 * Columna derecha de la vista de juego.
 *
 * Orden: perfiles del juego, hardware, acciones rápidas. Los perfiles van primero porque
 * son lo accionable; el hardware es informativo y las acciones son el final natural.
 */
export function GameSidebar({
  hardware,
  perfiles,
  onMeasurePerformance: _onMeasurePerformance,
}: GameSidebarProps) {
  return (
    <div className="space-y-3">
      {/* Perfiles del juego */}
      <PerfilesDelJuego {...perfiles} />

      {/* Hardware Profile */}
      {hardware && (
        <aside className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
          <h3 className="text-base font-bold mb-3 text-[var(--text)]">Tu hardware</h3>
          <div className="space-y-2">
            <div className="flex items-start gap-3 text-sm">
              <span className="text-[var(--text-muted)] min-w-[70px]">Sistema</span>
              <strong className="text-[var(--text)] text-right flex-1">{hardware.distro}</strong>
            </div>
            <div className="flex items-start gap-3 text-sm">
              <span className="text-[var(--text-muted)] min-w-[70px]">Gráficos</span>
              <strong className="text-[var(--text)] text-right flex-1 break-words">{hardware.gpu}</strong>
            </div>
            <div className="flex items-start gap-3 text-sm">
              <span className="text-[var(--text-muted)] min-w-[70px]">CPU</span>
              <strong className="text-[var(--text)] text-right flex-1 break-words">{hardware.cpu}</strong>
            </div>
            <div className="flex items-start gap-3 text-sm">
              <span className="text-[var(--text-muted)] min-w-[70px]">RAM</span>
              <strong className="text-[var(--text)] text-right flex-1">
                {hardware.ram_gb.toFixed(1)} GB
              </strong>
            </div>
            <div className="flex items-start gap-3 text-sm">
              <span className="text-[var(--text-muted)] min-w-[70px]">Kernel</span>
              <strong className="text-[var(--text)] text-right flex-1">{hardware.kernel}</strong>
            </div>
            {hardware.ntsync && (
              <div className="flex items-start gap-3 text-sm">
                <span className="text-[var(--text-muted)] min-w-[70px]">NTSYNC</span>
                <strong className="text-[var(--compatible)] text-right flex-1">✓ Disponible</strong>
              </div>
            )}
          </div>
        </aside>
      )}

      {/*
        [6.5.D.1] Aquí vivía «Acciones rápidas» con su único botón, «Pruebas del juego».
        Ese botón subió a la cabecera de la ficha (App.tsx) para estar visible sin
        desplazarse. Al quedarse sin acciones, el bloque se retira entero: un título sin
        contenido ocupa espacio y no dice nada.

        `onMeasurePerformance` sigue aceptándose (la app lo pasa) pero no se pinta: su
        acción ya está dentro de la ventana de pruebas.
      */}
    </div>
  );
}
