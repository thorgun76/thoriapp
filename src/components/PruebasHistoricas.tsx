import { useMemo } from 'react';
import { ArrowLeft } from 'lucide-react';
import type { Benchmark } from '../lib/types';
import type { JuegoConDatos } from '../lib/api';
import { ordenarPorFechaDesc } from '../lib/format';

/**
 * Vista de consulta de las pruebas guardadas de un juego **no detectado** (6.5.E.1).
 *
 * No reutiliza `PruebasJuego` como contenedor: aquel arrastra, sin condiciones, la carga
 * nominal (`useBenchmarks` con `currentAppid`/`currentGameName`), la captura de pruebas
 * nuevas, la optimización, la gestión de perfiles y comparaciones y el borrado masivo por
 * AppID y nombre. Nada de eso tiene sentido para un juego que la biblioteca no ve, y
 * desactivarlo con banderas habría convertido el componente en dos componentes.
 *
 * Aquí solo se **consulta**: la lista identifica cada grabación por lo que quedó registrado
 * y abre su detalle. No hay «Medir», «Optimizar», «Lanzar», ni borrado de ningún tipo.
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

  const contador = useMemo(() => {
    if (total === 1) return '1 prueba guardada';
    return `${total} pruebas guardadas`;
  }, [total]);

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
        Este juego no aparece en tu biblioteca. Sus pruebas guardadas se conservan y puedes
        consultarlas aquí.
      </p>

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
