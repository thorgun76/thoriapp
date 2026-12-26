import { lazy, Suspense, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { ArrowLeft } from 'lucide-react';
import type { Benchmark } from '../lib/types';
import type { JuegoConDatos } from '../lib/api';
import { ordenarPorFechaDesc } from '../lib/format';
import { desplazar, desplazamientoDe } from '../lib/desplazamiento';

const ComparacionesHistoricas = lazy(() =>
  import('./DashboardView').then((m) => ({ default: m.DashboardView }))
);

/**
 * Vista de consulta de las pruebas guardadas de un juego **no detectado** (6.5.E.1).
 *
 * No reutiliza `PruebasJuego` como contenedor: aquel arrastra, sin condiciones, la carga
 * nominal (`useBenchmarks` con `currentAppid`/`currentGameName`), la captura de pruebas
 * nuevas, la optimización, la gestión de perfiles y el borrado masivo por AppID y nombre.
 * Nada de eso tiene sentido para un juego que la biblioteca no ve.
 *
 * Las grabaciones siguen siendo de solo consulta. UX-08 añade consulta y borrado individual
 * de comparaciones por ids acreditados, reutilizando su vista de detalle. No hay «Medir»,
 * «Optimizar», «Lanzar» ni borrado masivo en este contexto.
 */

/**
 * Cruza los identificadores que resolvió Rust con las grabaciones leídas.
 *
 * **No compara nombres, AppID ni claves.** La pertenencia ya la decidió Rust al construir
 * `idsDePruebas`; aquí solo se seleccionan esos ids exactos, igual que `PruebasJuego` hace
 * con `idsDeComparaciones`. Reconstruir la pertenencia en React sería un segundo motor de
 * identidad.
 *
 * Devuelve además la discrepancia, si la hay, para poder decirla en vez de esconderla:
 *
 * - `faltan`: ids pedidos que ya no están en el historial (se borraron o el recorte de
 *   `trim_history` los descartó después de construirse el inventario).
 * - `duplicados`: un id pedido que aparece **más de una vez** en el historial. Es una
 *   inconsistencia de los datos, no algo que se pueda resolver eligiendo uno: se informa y
 *   no se pinta ninguno de los dos, porque elegir sería inventar cuál es el bueno.
 */
export function proyectarPruebas(
  ids: readonly string[],
  historial: readonly Benchmark[]
): { pruebas: Benchmark[]; faltan: number; duplicados: string[] } {
  // Un id repetido en la petición no debe producir filas repetidas.
  const pedidos = [...new Set(ids)];

  const porId = new Map<string, Benchmark[]>();
  for (const b of historial) {
    const previos = porId.get(b.id);
    if (previos) previos.push(b);
    else porId.set(b.id, [b]);
  }

  const pruebas: Benchmark[] = [];
  let faltan = 0;
  const duplicados: string[] = [];

  for (const id of pedidos) {
    const encontrados = porId.get(id);
    if (!encontrados) {
      faltan += 1;
      continue;
    }
    if (encontrados.length > 1) {
      // No se elige uno arbitrariamente.
      duplicados.push(id);
      continue;
    }
    pruebas.push(encontrados[0]);
  }

  return {
    pruebas: ordenarPorFechaDesc(pruebas, (b: Benchmark) => b.timestamp),
    faltan,
    duplicados,
  };
}

/** Texto legible de una grabación, con lo que quedó registrado. */
function resumenDePrueba(b: Benchmark): string {
  const partes: string[] = [];
  if (b.timestamp) partes.push(b.timestamp);
  if (typeof b.avg_fps === 'number') partes.push(`${b.avg_fps.toFixed(1)} FPS medios`);
  return partes.join(' · ');
}

export function PruebasHistoricas({
  juego,
  pruebas,
  faltan,
  duplicados,
  cargando,
  error,
  onAbrirDetalle,
  onVolver,
}: {
  juego: JuegoConDatos;
  pruebas: Benchmark[];
  /** Ids pedidos que ya no existen en el historial. */
  faltan: number;
  /** Ids que aparecen repetidos en el historial: no se pinta ninguno. */
  duplicados: string[];
  cargando: boolean;
  error: string | null;
  onAbrirDetalle: (b: Benchmark) => void;
  onVolver: () => void;
}) {
  const total = pruebas.length;
  const [viendoComparaciones, setViendoComparaciones] = useState(false);
  const posicionAnterior = useRef<number | null>(null);
  const botonComparaciones = useRef<HTMLButtonElement>(null);
  const scroller = () => document.querySelector<HTMLElement>('main .overflow-y-auto');

  const abrirComparaciones = () => {
    posicionAnterior.current = desplazamientoDe(scroller());
    setViendoComparaciones(true);
  };
  useLayoutEffect(() => {
    if (viendoComparaciones) {
      desplazar(scroller(), 0);
    } else if (posicionAnterior.current !== null) {
      desplazar(scroller(), posicionAnterior.current);
      posicionAnterior.current = null;
      botonComparaciones.current?.focus({ preventScroll: true });
    }
  }, [viendoComparaciones]);

  const contador = useMemo(() => {
    const grabaciones = total === 1 ? '1 prueba guardada' : `${total} pruebas guardadas`;
    const n = juego.idsDeComparaciones.length;
    const comparaciones = n === 1 ? '1 comparación guardada' : `${n} comparaciones guardadas`;
    return n === 0 ? grabaciones : total === 0 ? comparaciones : `${grabaciones} · ${comparaciones}`;
  }, [total, juego.idsDeComparaciones.length]);

  if (viendoComparaciones) {
    return (
      <Suspense fallback={<p role="status">Cargando comparaciones…</p>}>
        <ComparacionesHistoricas contexto={{
          titulo: juego.etiqueta,
          ids: juego.idsDeComparaciones,
          onVolver: () => setViendoComparaciones(false),
        }} />
      </Suspense>
    );
  }

  return (
    <section className="space-y-4" aria-labelledby="pruebas-historicas-titulo">
      <div className="flex items-start gap-3">
        <button
          type="button"
          onClick={onVolver}
          className="mt-0.5 p-2 rounded-lg border border-[var(--border)] hover:border-action/50 text-[var(--text-dim)] hover:text-[var(--text)]"
          aria-label="Volver a los juegos no instalados"
        >
          <ArrowLeft className="w-4 h-4" />
        </button>
        <div className="min-w-0">
          <h2 id="pruebas-historicas-titulo" className="text-lg font-semibold truncate">
            {juego.etiqueta}
          </h2>
          <p className="text-sm text-[var(--text-dim)]">{contador}</p>
        </div>
      </div>

      {/* El juego no está en la biblioteca, pero sus pruebas se conservan: se dice sin
          afirmar que esté desinstalado, porque «no detectado» es todo lo que consta. */}
      <p className="text-xs text-[var(--text-dim)]">
        {juego.idsDeComparaciones.length > 0
          ? 'Este juego no aparece en tu biblioteca. Puedes consultar sus grabaciones y comparaciones conservadas aquí.'
          : 'Este juego no aparece en tu biblioteca. Sus pruebas guardadas se conservan y puedes consultarlas aquí.'}
      </p>

      {juego.idsDeComparaciones.length > 0 && (
        <button ref={botonComparaciones} type="button" onClick={abrirComparaciones}
          className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] border border-[var(--border)] hover:border-action/50">
          Ver comparaciones guardadas
        </button>
      )}

      {error && (
        <p
          role="alert"
          className="p-3 rounded-lg bg-[var(--caution-bg)] border border-[var(--caution)] text-sm"
        >
          No se pudieron leer tus pruebas: {error}
        </p>
      )}

      {/* Las discrepancias se dicen. Un contador que no cuadra con lo que se ve, sin
          explicación, se lee como pérdida de datos. */}
      {faltan > 0 && (
        <p className="p-3 rounded-lg bg-[var(--caution-bg)] border border-[var(--caution)] text-sm">
          {faltan === 1
            ? 'Falta 1 de las pruebas registradas en el inventario: puede haberse borrado o haber salido del historial.'
            : `Faltan ${faltan} de las pruebas registradas en el inventario: pueden haberse borrado o haber salido del historial.`}
        </p>
      )}

      {duplicados.length > 0 && (
        <p
          role="alert"
          className="p-3 rounded-lg bg-[var(--caution-bg)] border border-[var(--caution)] text-sm"
        >
          Hay {duplicados.length === 1 ? 'una grabación' : `${duplicados.length} grabaciones`} con
          identificador repetido en el historial. No se muestra ninguna de ellas para no elegir
          una arbitrariamente.
        </p>
      )}

      {cargando && <p className="text-sm text-[var(--text-dim)]">Cargando pruebas…</p>}

      {!cargando && !error && total === 0 && (
        <p className="text-sm text-[var(--text-dim)]">
          No hay pruebas que mostrar de este juego.
        </p>
      )}

      {total > 0 && (
        <ul className="space-y-2">
          {pruebas.map((b) => (
            <li key={b.id}>
              <button
                type="button"
                onClick={() => onAbrirDetalle(b)}
                className="w-full text-left p-3 rounded-lg bg-[var(--card)] border border-[var(--border)] hover:border-action/50"
                aria-label={`Ver el detalle de la prueba ${resumenDePrueba(b)}`}
              >
                <span className="block text-sm font-medium">{resumenDePrueba(b)}</span>
                {b.launch_command && (
                  <span className="block mt-1 text-xs text-[var(--text-dim)] font-mono truncate">
                    {b.launch_command}
                  </span>
                )}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
