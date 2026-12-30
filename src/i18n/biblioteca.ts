import { mensaje, type Mensaje, type Translate } from './recursos';
import type { FuenteInstalada, ResumenInstalado } from '../hooks/useLibrary';

export function recuentoPruebas(t: Translate, count: number): string {
  return t(count === 1 ? 'library.recordingOne' : 'library.recordingMany', { count });
}

export function recuentoComparaciones(t: Translate, count: number): string {
  return t(count === 1 ? 'library.comparisonOne' : 'library.comparisonMany', { count });
}

/**
 * Instantánea de presentación del resumen ya aplicado. No almacena prosa traducida,
 * no modifica recuentos ni deduce cobertura. El desglose conserva el orden recibido.
 * La firma no depende del idioma; useToast mantiene su deduplicación y su plazo.
 */
export function mensajeResultadoBiblioteca(
  r: ResumenInstalado,
  fuentes: readonly FuenteInstalada[],
): Mensaje {
  if (r.falloIpc) return mensaje('library.scanIpcToast');
  if (r.falloProcesamiento || r.falloPreparacion) return mensaje('library.scanProcessingWarning');
  const key = r.coberturaLimitada ? 'library.scanPartial' : 'library.scanComplete';
  const total = r.totalVisible;
  const vacioConfirmado = r.vacioConfirmado;
  const counts = fuentes.filter(f => r.porLauncher[f] > 0)
    .map(f => ({ source: f, count: r.porLauncher[f] }));
  return {
    key,
    firma: JSON.stringify([total, vacioConfirmado, counts]),
    render: t => {
      let summary: string;
      if (total > 0) {
        const games = t(total === 1 ? 'library.scanGameOne' : 'library.scanGameMany', { count: total });
        const sources = counts.map(c => t('library.scanSource', c)).join(', ');
        summary = sources ? t('library.scanSummary', { games, sources }) : games;
      } else {
        // Cero resultados aceptados no implica ausencia física ni cobertura completa.
        summary = t(vacioConfirmado ? 'library.scanEmpty' : 'library.scanUnconfirmed');
      }
      return t(key, { summary });
    },
  };
}
