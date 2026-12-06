import { useState, type ReactNode } from 'react';
import { Activity, AlertCircle, ChevronDown, Gauge, Info } from 'lucide-react';
import type { BenchmarkComparison, GroupComparison } from '../lib/types';
import type { EvaluacionPersistida } from '../lib/api';
import {
  formatearCifra,
  presentarEvaluacion,
  textoDeEtiqueta,
} from '../lib/presentacionEvaluacion';
import { etiquetasDe } from '../lib/etiquetas';
import {
  buildRows,
  levelDePreferencia,
  preferenciaDe,
  tituloDeCabecera,
  TONO_STYLE,
} from './comparisonRows';
import { motivoDeDescriptiva } from './SavedComparisonDetail';
import { CompareMeter } from './BenchmarksView';
import { DetailsTable } from './BenchmarksView';

type EstadoDeEvidencia =
  | { tipo: 'sin_evidencia_que_mostrar' }
  | { tipo: 'sin_repeticiones' }
  | { tipo: 'no_concluyente' }
  | { tipo: 'hay_veredicto' };

function estadoDeEvidencia(rows?: GroupComparison[] | null): EstadoDeEvidencia {
  if (!rows || rows.length === 0) return { tipo: 'sin_evidencia_que_mostrar' };
  if (rows.some((r) => r.veredicto === 'mejora' || r.veredicto === 'empeora')) {
    return { tipo: 'hay_veredicto' };
  }
  // Ninguna métrica llegó a veredicto: ¿es por falta de repeticiones o por margen?
  // El umbral lo decide Rust (`datos_insuficientes`); aquí no se re-deriva.
  const sinRepeticiones = rows.some((r) => r.veredicto === 'datos_insuficientes');
  return sinRepeticiones ? { tipo: 'sin_repeticiones' } : { tipo: 'no_concluyente' };
}

export function ComparisonResultCard({
  evaluacion,
  comparison,
  onClose,
  closeLabel = 'Cerrar comparación',
  title = 'Resultado de la comparación',
  groupRows,
  children,
}: {
  /**
   * Evaluación calculada por Rust para esta comparación.
   *
   * **Obligatoria a propósito**: no hay una tarjeta de resultado sin evaluación. Si se
   * quisiera pintar una comparación histórica, se hace con el modelo de presentación de
   * una guardada, no aquí.
   */
  evaluacion: EvaluacionPersistida;
  comparison: BenchmarkComparison;
  onClose?: () => void;
  closeLabel?: string;
  title?: string;
  /**
   * Comparación de todas las grabaciones del juego. Es la que puede decir si la
   * diferencia de estas dos es real; la de una sola contra otra no puede.
   */
  groupRows?: GroupComparison[] | null;
  children?: ReactNode;
}) {
  const [showDetails, setShowDetails] = useState(false);

  // Único modelo de presentación: el mismo que usan «Mis pruebas» y el panel. No hay
  // aquí ninguna regla: estado, preferencia y margen vienen ya decididos por Rust.
  const etiquetas = etiquetasDe(comparison);
  const modelo = presentarEvaluacion(evaluacion, comparison, { origen: 'evaluada' });
  const rows = buildRows(comparison);

  const style = TONO_STYLE[modelo.tono];
  const VerdictIcon = style.Icon;

  const smoothRow = rows.find((rr) => rr.key === 'smooth')!;
  const avg = modelo.descriptivas.fpsAntes != null && modelo.descriptivas.fpsDespues != null
    ? { antes: modelo.descriptivas.fpsAntes, despues: modelo.descriptivas.fpsDespues, pct: modelo.descriptivas.diferenciaFpsPct }
    : null;

  // La estabilidad es **descriptiva**: se dice qué mide y qué no, nunca quién gana. Rust
  // no la evalúa, así que aquí no puede haber ni preferencia ni «mejor con».
  const estRef = modelo.descriptivas.estabilidad?.referencia ?? null;
  const estCand = modelo.descriptivas.estabilidad?.candidata ?? null;
  const smoothFooter =
    estRef == null || estCand == null
      ? 'No hay datos suficientes para describir la estabilidad.'
      // C3-19: el índice es un número con decimales de máquina; se enseña redondeado y
      // sin signo, porque no afirma una dirección. Redondear aquí no lo altera: el dato
      // guardado y el que usa el resto del modelo siguen intactos.
      : `Índice descriptivo (0-100): ${formatearCifra(estRef.indice, 0)} → ${formatearCifra(estCand.indice, 0)}. Mide qué parte de la velocidad media se mantiene en los peores momentos; no dice si el juego va lo bastante rápido ni si la diferencia es real.`;

  const margen = modelo.margenAplicado;
  const evidencia = estadoDeEvidencia(groupRows);
  const margenTexto = margen != null ? `${margen.toFixed(1)} %` : null;

  return (
    <article
      className="p-5 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl shadow-action/10"
    >
      <h3 className="text-base font-bold text-[var(--text)] mb-4">{title}</h3>

      {modelo.limitaciones.length > 0 && (
        <div className="mb-4 p-3 rounded-lg bg-[var(--caution-bg)] border border-caution/50 space-y-1.5">
          {modelo.limitaciones.map((l) => (
            <p key={l.codigo} className="text-xs text-[var(--caution)] font-semibold flex items-start gap-2">
              <AlertCircle className="w-4 h-4 shrink-0" />
              {textoDeEtiqueta(l)}
            </p>
          ))}
        </div>
      )}

      {/* Veredicto: una sola fuente, la evaluación de Rust. */}
      <div className={`p-5 rounded-xl border-2 mb-4 flex items-start gap-4 ${style.box}`}>
        <div className={`w-12 h-12 rounded-xl flex items-center justify-center shrink-0 ${style.iconBox}`}>
          <VerdictIcon className={`w-6 h-6 ${style.text}`} />
        </div>
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2 mb-1">
            <p className={`text-xl font-bold ${style.text}`}>{tituloDeCabecera(modelo, etiquetas)}</p>
            {modelo.confianza && (
              <span className="text-[11px] font-bold px-2 py-0.5 rounded-md bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)]">
                {textoDeEtiqueta(modelo.confianza)}
              </span>
            )}
          </div>

          {/* Cobertura: una evaluación parcial no es una victoria global, y se dice.
              [F9] Se distinguen **tres** coberturas, no dos. Rust emite
              `evaluacion_parcial` en cuanto alguna métrica decisoria no se pudo juzgar
              —incluso si **ninguna** se juzgó (`evaluadas === 0`)—, así que la etiqueta
              «solo juzgó parte» contradecía el número que la propia frase enseñaba al lado.
              Con cero no se juzgó parte: no se juzgó nada. Sigue siendo Rust quien decide
              que la evaluación es parcial; aquí solo se elige la redacción que no se
              contradice con el recuento.

              [F9.B] La etiqueta de `evaluacion_parcial` ya no dice «solo juzgó parte»:
              esa frase era una **traducción de presentación de TypeScript**
              (`presentacionEvaluacion.ts`), no un texto que emitiera Rust. Ahora dice «no
              se pudieron juzgar todas las métricas», que se cumple tanto con cero
              evaluadas como con una parte. */}
          {modelo.cobertura.parcial && modelo.cobertura.evaluadas === 0 && (
            <p className="text-sm text-[var(--text)] mt-1">
              Ninguna de las {modelo.cobertura.totales} métricas se pudo juzgar. El veredicto
              describe lo que se observó en los datos, no una preferencia entre pruebas.
            </p>
          )}
          {modelo.cobertura.parcial && modelo.cobertura.evaluadas > 0 && (
            <p className="text-sm text-[var(--text)] mt-1">
              Se pudieron juzgar {modelo.cobertura.evaluadas} de {modelo.cobertura.totales}{' '}
              métricas; el resto no se pudo decidir. Lo que favorece a una prueba no convierte
              el resultado en una victoria: las demás quedaron fuera.
            </p>
          )}
          {/* C3-18: `evaluadas` incluye las indistintas a propósito (participaron), pero
              «con preferencia establecida» es otra cosa. Se dicen por separado para no
              afirmar una preferencia que el motor no emitió. */}
          {modelo.quienFavorece == null && modelo.cobertura.evaluadas > 0 && !modelo.cobertura.parcial && (
            <p className="text-sm text-[var(--text)] mt-1">
              {modelo.cobertura.conPreferencia > 0
                ? `${modelo.cobertura.conPreferencia} de ${modelo.cobertura.totales} métricas con preferencia establecida`
                : `${modelo.cobertura.totales} métricas evaluadas, ninguna con preferencia establecida`}
              {modelo.cobertura.indistintas > 0 &&
                ` (${modelo.cobertura.indistintas} indistinta${modelo.cobertura.indistintas === 1 ? '' : 's'}: la diferencia quedó dentro del margen)`}
              .
            </p>
          )}

          {/* C3-17: ruido estimado y margen aplicado son dos cifras distintas y se nombran
              por separado, cada una con lo que es. No son un intervalo de confianza ni una
              garantía de reproducibilidad: el ruido es una estimación de la variación entre
              mediciones, y el margen es lo que la evaluación exigió para afirmar un cambio. */}
          {(margenTexto || modelo.ruidoCombinado != null) && (
            <div className="mt-2 space-y-1">
              {modelo.ruidoCombinado != null && (
                <p className="text-xs text-[var(--text-muted)] flex items-start gap-1.5">
                  <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                  <span>
                    Ruido combinado estimado: <strong>±{formatearCifra(modelo.ruidoCombinado, 1)} %</strong>.
                    Es la variación esperada entre mediciones, no un intervalo de confianza.
                  </span>
                </p>
              )}
              {margenTexto && (
                <p className="text-xs text-[var(--text-muted)] flex items-start gap-1.5">
                  <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                  <span>
                    Margen aplicado por la evaluación: <strong>{margenTexto}</strong>. Por
                    debajo de esa diferencia no se afirma un cambio. Repite la prueba antes
                    de decidir.
                  </span>
                </p>
              )}
            </div>
          )}
          {/* C3-23: el aviso dice lo que el resultado permite decir. «Dentro del ruido»
              solo se afirma cuando el motor concluye `no_concluyente` con repeticiones; si
              lo que falta son grabaciones, se pide grabar, no se diagnostica el ruido. */}
          {/* [F12] Los motivos **concretos** que Rust registró, en el resultado actual.
              Antes solo los veía la comparación guardada, así que la misma evaluación
              descriptiva decía menos en la pantalla donde se acababa de calcular. Se
              reutiliza `motivoDeDescriptiva` —la misma función que usa «Mis pruebas»— para
              no tener dos traducciones que puedan divergir.

              No se inventa un titular cuando no hay veredicto y los motivos son otros: se
              enseña el motivo tal como lo nombró el motor. El veredicto, la cobertura y las
              preferencias no se tocan: esto solo explica lo que ya venía decidido.

              [ajuste F12] La condición era `quienFavorece == null && motivos.length > 0`, y
              la ausencia de ganadora **no** implica que la comparación sea descriptiva. Rust
              rellena `motivos` en dos estados más: `datos_insuficientes` registra
              `sin_margen` o `sin_metricas_medibles` (evaluacion.rs, ramas `margen.is_none()`
              y `elegibles_medibles == 0`). Con esos códigos `motivoDeDescriptiva` caía en su
              texto de reserva —«no detalló por qué»—, que es **falso**: el motor sí lo había
              detallado. Y el bloque hablaba de comparabilidad en un caso que no lo es.

              La condición ahora pregunta por el estado que el propio contrato ya publica:
              `veredicto.motivo === 'solo_descriptiva'`. Es justo el único estado en el que
              Rust emite los motivos de metodología y hardware (`!permiso_interpretativo`), así
              que no se duplica ninguna regla de negocio: se lee lo que ya venía decidido. */}
          {modelo.veredicto.tipo === 'sin_veredicto' &&
            modelo.veredicto.motivo === 'solo_descriptiva' &&
            modelo.motivos.length > 0 && (
            <div className="mt-2 space-y-1" data-testid="motivos-comparabilidad">
              <p className="text-xs text-[var(--text)] font-semibold">
                {motivoDeDescriptiva(modelo.motivos)}
              </p>
              <ul className="space-y-1">
                {modelo.motivos.map((m) => (
                  <li
                    key={m.codigo}
                    className="text-xs text-[var(--text-muted)] flex items-start gap-1.5"
                    data-testid={`motivo-${m.codigo}`}
                  >
                    <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                    <span>{textoDeEtiqueta(m)}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
          {evidencia.tipo === 'sin_repeticiones' && (
            <p className="text-xs font-semibold text-[var(--caution)] mt-2 flex items-start gap-1.5">
              <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
              <span>
                Faltan repeticiones para sostener este cambio: no hay suficientes
                grabaciones de cada configuración. Graba la misma escena varias veces antes
                y después.
              </span>
            </p>
          )}
          {evidencia.tipo === 'no_concluyente' && (
            <p className="text-xs font-semibold text-[var(--caution)] mt-2 flex items-start gap-1.5">
              <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
              <span>
                Con las repeticiones que tienes, el cambio entre las dos configuraciones no
                se distingue del ruido entre partidas.
              </span>
            </p>
          )}
        </div>
      </div>

      {/* FPS medios y estabilidad. El nivel de los FPS sale de la preferencia que
          estableció el motor; la estabilidad no tiene nivel porque no se evalúa. */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
        <CompareMeter
          icon={<Gauge className="w-4 h-4 text-[var(--action)]" />}
          title="FPS medios"
          help="Cuántas imágenes por segundo (FPS) muestra el juego."
          base={avg?.antes ?? 0}
          test={avg?.despues ?? 0}
          decimals={0}
          unit=" FPS"
          level={levelDePreferencia(preferenciaDe(modelo, 'avg_fps'))}
          etiquetaBase={etiquetas.antes}
          etiquetaTest={etiquetas.despues}
          footer={
            avg == null || avg.pct == null
              ? 'No hay FPS medios guardados.'
              : `${avg.despues - avg.antes >= 0 ? '+' : ''}${(avg.despues - avg.antes).toFixed(1)} FPS (${avg.pct >= 0 ? '+' : ''}${avg.pct.toFixed(1)} %)${margenTexto ? `, margen ${margenTexto}` : ''}.`
          }
        />
        <CompareMeter
          icon={<Activity className="w-4 h-4 text-[var(--action)]" />}
          title="Estabilidad de FPS"
          help="Índice propio de Thoriapp (0-100): qué parte de la velocidad media se mantiene en los peores momentos. Alto no significa que la velocidad sea suficiente."
          base={smoothRow.base}
          test={smoothRow.test}
          decimals={0}
          unit=""
          /* C3-19: índice con techo conocido, escala absoluta 0-100. Sin esto la barra se
             dibujaba relativa a la mayor de las dos grabaciones (73 → 100 %, 62 → 85 %). */
          escalaAbsoluta={100}
          /* C3-19b: un decimal en el extremo, para que la cifra visible y la diferencia
             (−11,7 puntos) hablen del mismo número. */
          precisionMostrada={1}
          /* Descriptiva: sin preferencia, sin chip de «mejor/peor», sin veredicto. */
          level="descriptiva"
          etiquetaBase={etiquetas.antes}
          etiquetaTest={etiquetas.despues}
          footer={smoothFooter}
        />
      </div>

      {/* Detalles técnicos */}
      <button
        type="button"
        onClick={() => setShowDetails((s) => !s)}
        aria-expanded={showDetails}
        className="w-full flex items-center justify-between px-4 py-2.5 rounded-lg text-sm font-semibold text-[var(--text-muted)] bg-[var(--bg)] border border-[var(--border)] hover:border-action/50 hover:text-[var(--text)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
      >
        Ver detalles técnicos
        <ChevronDown className={`w-4 h-4 transition-transform duration-200 ${showDetails ? 'rotate-180' : ''}`} />
      </button>
      {showDetails && (
        <DetailsTable
          rows={rows}
          modelo={modelo}
          etiquetaBase={etiquetas.antes}
          etiquetaTest={etiquetas.despues}
        />
      )}

      {children}

      {onClose && (
        <button
          type="button"
          onClick={onClose}
          className="w-full mt-4 px-4 py-2.5 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] hover:border-action/50 transition-all duration-200"
        >
          {closeLabel}
        </button>
      )}
    </article>
  );
}
