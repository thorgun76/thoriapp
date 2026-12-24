import { useEffect, useId, useRef, useState } from 'react';
import { Copy, Terminal } from 'lucide-react';
import type { Benchmark } from '../lib/types';
import { etiquetaPrueba, textoComando } from '../lib/pruebaLabel';

/**
 * «Prueba N» y su botón «Comando» con el comando registrado.
 *
 * ## Por qué existe
 *
 * «Antes» y «Después» no dicen nada por sí solos: sin saber qué se cambió, una comparación
 * es un antes/después de qué. El número identifica la grabación de forma estable (lo asigna
 * el backend al guardar y no cambia nunca) y el comando queda a un gesto de distancia.
 *
 * ## Por qué el comando no está siempre a la vista
 *
 * Un comando como `mesa_glthread=true game-performance mangohud %command%` ocupa dos líneas
 * y ensucia la lista. Detrás de «Comando» se consulta cuando hace falta; `Configuración
 * comparada` sigue enseñando los dos completos al comparar.
 *
 * ## Interacción (UX-01/UX-02)
 *
 * El número es texto informativo y no interactivo. El panel se abre **sólo** con el botón
 * «Comando»: ni al pasar el ratón ni al recibir foco, para que exista una única forma de
 * abrirlo y el panel no aparezca por accidente al recorrer la pantalla.
 *
 * El panel contiene una acción interactiva («Copiar»), así que no se anuncia como
 * `role="tooltip"`: es un *disclosure* —un botón nativo con `aria-expanded` y
 * `aria-controls`— sobre un panel que sólo existe en el DOM mientras está abierto. Eso es
 * lo que evita el defecto anterior: un panel oculto con `pointer-events-none` y
 * `role="tooltip"` dejaba el botón «Copiar» inalcanzable con el ratón, y la apertura por
 * hover (CSS) era independiente del estado de React, con lo que no se podía recorrer la
 * distancia entre activador y panel.
 *
 * ## Accesibilidad
 *
 * - `Enter` y `Espacio` activan el botón de forma nativa.
 * - `Escape` cierra el panel y devuelve el foco al botón «Comando».
 * - Un clic fuera cierra el panel (también en táctil).
 * - Cerrado, el panel no está en el DOM: no deja controles invisibles en el recorrido de
 *   Tab ni en el árbol de accesibilidad.
 */

export interface PruebaNProps {
  /** Grabación a la que se refiere la etiqueta. `null` = no hay dato. */
  bench: Benchmark | null | undefined;
  /** Copia el comando al portapapeles. Si falta, no se ofrece el botón de copiar. */
  onCopy?: (texto: string) => void;
  /** Clase extra para la etiqueta (color, tamaño). */
  className?: string;
  /**
   * Variante compacta para listas: sólo el número, sin botón «Comando».
   *
   * En la lista de «Mis pruebas» el número identifica la fila; el comando se consulta al
   * abrir la prueba, donde ya está el panel completo y la configuración comparada.
   * Dibujar un botón por fila multiplica nodos sin que nadie lo abra desde ahí.
   */
  compacto?: boolean;
}

export function PruebaN({ bench, onCopy, className = '', compacto = false }: PruebaNProps) {
  const panelId = useId();
  const [abierto, setAbierto] = useState(false);
  const raiz = useRef<HTMLSpanElement>(null);
  const disparador = useRef<HTMLButtonElement>(null);

  // Un clic fuera cierra el panel: sin esto, en táctil se queda abierto para siempre.
  useEffect(() => {
    if (!abierto) return;
    const fuera = (e: MouseEvent | TouchEvent) => {
      if (raiz.current && !raiz.current.contains(e.target as Node)) setAbierto(false);
    };
    document.addEventListener('mousedown', fuera);
    document.addEventListener('touchstart', fuera);
    return () => {
      document.removeEventListener('mousedown', fuera);
      document.removeEventListener('touchstart', fuera);
    };
  }, [abierto]);

  const comando = textoComando(bench ?? null);
  const textoCompleto = comando ?? 'Comando no registrado';
  // Al portapapeles va el comando **sin** el prefijo «Steam:»/«Comando:», que es solo
  // presentación: pegado en Steam, ese prefijo sería un argumento inválido.
  const paraCopiar = comando ? comando.replace(/^(Steam|Comando): /, '') : null;

  if (compacto) {
    return <span className={className}>{etiquetaPrueba(bench)}</span>;
  }

  const etiqueta = etiquetaPrueba(bench);

  return (
    <span
      ref={raiz}
      className="relative inline-flex flex-wrap items-center gap-x-1.5 gap-y-1"
      onKeyDown={(e) => {
        if (e.key === 'Escape' && abierto) {
          // Escape cierra y devuelve el foco al activador: quedarse con el foco dentro de
          // un panel que ya no existe dejaría al usuario sin referencia.
          setAbierto(false);
          disparador.current?.focus();
        }
      }}
    >
      {/* Texto informativo: identifica la grabación, no es un control. */}
      <span className={className}>{etiqueta}</span>

      <button
        ref={disparador}
        type="button"
        aria-expanded={abierto}
        aria-controls={panelId}
        // El nombre accesible incluye la prueba para que, con varias filas, cada botón
        // «Comando» se distinga del resto.
        aria-label={`Comando de la ${etiqueta}`}
        onClick={() => setAbierto((v) => !v)}
        className="shrink-0 inline-flex items-center gap-1.5 rounded-lg border border-[var(--border-hover)] bg-[var(--surface)] px-2 py-1.5 text-xs font-semibold text-[var(--action)] transition-colors hover:border-[var(--action)] hover:bg-[var(--action)]/10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
      >
        <Terminal className="h-3 w-3 shrink-0" aria-hidden="true" />
        Comando
      </button>

      {abierto && (
        <span
          id={panelId}
          // Sin `role="tooltip"`: el panel tiene un botón dentro. Es un disclosure.
          className="absolute left-0 top-full z-30 mt-1.5 w-72 max-w-[min(20rem,80vw)] rounded-lg border border-[var(--border-hover)] bg-[var(--card)] px-3 py-2 text-left text-[11px] font-normal leading-snug shadow-xl"
        >
          <span className="block font-semibold text-[var(--text-muted)]">
            {comando ? 'Comando registrado' : 'Sin dato'}
          </span>
          <span
            className={`mt-1 block break-all font-mono text-[11px] ${
              comando ? 'text-[var(--text)]' : 'italic text-[var(--text-dim)]'
            }`}
          >
            {textoCompleto}
          </span>
          {paraCopiar && paraCopiar !== 'sin opciones de lanzamiento' && onCopy ? (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                onCopy(paraCopiar);
              }}
              className="mt-2 inline-flex items-center gap-1.5 rounded px-1.5 py-0.5 text-[11px] font-semibold text-[var(--action)] hover:bg-[var(--action)]/10 focus:outline-none focus-visible:ring-1 focus-visible:ring-[var(--action)]"
            >
              <Copy className="h-3 w-3" aria-hidden="true" />
              Copiar
            </button>
          ) : null}
        </span>
      )}
    </span>
  );
}
