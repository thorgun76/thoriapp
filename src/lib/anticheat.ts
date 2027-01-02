import type { AntiCheatInfo } from './types';
import { translator, type Translate, type TranslationKey } from '../i18n/recursos';

/**
 * Traduce el estado de AreWeAntiCheatYet a algo que se pueda leer y accionar.
 *
 * Los cinco estados de la fuente no son obvios: `Running` (funciona, pero el anti-cheat
 * no está habilitado oficialmente) se confunde con `Supported` todo el tiempo, y la
 * diferencia importa mucho: en `Running` un parche del juego puede romperlo de un día
 * para otro sin que nadie lo haya prometido.
 */

export type AcSeverity = 'ok' | 'caution' | 'blocked' | 'unknown';

export interface AcVerdict {
  /** Etiqueta corta de presentación. */
  label: string;
  severity: AcSeverity;
  /** Qué significa para el jugador. */
  detail: string;
  /** Qué hacer al respecto, si hay algo que hacer. */
  advice: string | null;
}

type AcTextKey = Extract<TranslationKey, `antiCheat.${string}.${'label' | 'detail' | 'advice'}`>;
const traducirEs = translator('es');

// Los criterios y los códigos originales se mantienen separados de la presentación.
const VERDICTS = {
  supported: {
    severity: 'ok',
    label: 'antiCheat.supported.label',
    detail: 'antiCheat.supported.detail',
    advice: null,
  },
  running: {
    severity: 'caution',
    label: 'antiCheat.running.label',
    detail: 'antiCheat.running.detail',
    advice: 'antiCheat.running.advice',
  },
  planned: {
    severity: 'caution',
    label: 'antiCheat.planned.label',
    detail: 'antiCheat.planned.detail',
    advice: 'antiCheat.planned.advice',
  },
  broken: {
    severity: 'blocked',
    label: 'antiCheat.broken.label',
    detail: 'antiCheat.broken.detail',
    advice: 'antiCheat.broken.advice',
  },
  denied: {
    severity: 'blocked',
    label: 'antiCheat.denied.label',
    detail: 'antiCheat.denied.detail',
    advice: 'antiCheat.denied.advice',
  },
} as const satisfies Record<string, {
  severity: AcSeverity; label: AcTextKey; detail: AcTextKey; advice: AcTextKey | null;
}>;

function veredictoConocido(info: AntiCheatInfo | null | undefined) {
  const key = info?.status?.toLowerCase() ?? '';
  return Object.prototype.hasOwnProperty.call(VERDICTS, key)
    ? VERDICTS[key as keyof typeof VERDICTS] : undefined;
}

/** Veredicto completo a partir del estado. Un estado desconocido no se da por bueno. */
export function antiCheatVerdict(info: AntiCheatInfo | null | undefined, t: Translate = traducirEs): AcVerdict {
  if (!info || !info.status) {
    return {
      label: t('antiCheat.noData.label'),
      severity: 'unknown',
      detail: t('antiCheat.noData.detail'),
      advice: null,
    };
  }

  const known = veredictoConocido(info);
  if (!known) {
    return {
      label: info.status,
      severity: 'unknown',
      detail: t('antiCheat.unknown.detail'),
      advice: null,
    };
  }
  return {
    severity: known.severity,
    label: t(known.label),
    detail: t(known.detail),
    advice: known.advice ? t(known.advice) : null,
  };
}

/** ¿Hay que avisar antes de que el usuario pierda el tiempo configurando? */
export const isBlocked = (info: AntiCheatInfo | null | undefined): boolean =>
  veredictoConocido(info)?.severity === 'blocked';

/**
 * ¿La app debe NEGARSE a generar un comando de lanzamiento para este juego?
 *
 * Es la puerta dura, y es más estrecha que `isBlocked` a propósito:
 *
 * - `Denied` aquí significa «el desarrollador ha descartado Linux/Steam Deck».
 *   No hay ajuste que arregle una decisión del desarrollador, y seguir un consejo
 *   de la app con un anti-cheat denegado es el error más caro posible (un baneo).
 * - `Broken` NO se bloquea: el juego no arranca, pero no hay riesgo de cuenta y el
 *   usuario puede tener una versión antigua. El aviso ya está en la tarjeta.
 * - Sin datos (`null`) NO se bloquea: sería negativo por defecto sobre juegos que
 *   funcionan perfectamente, y el catálogo de AreWeAntiCheatYet no cubre todo Steam.
 * - Un estado desconocido tampoco bloquea, por el mismo motivo.
 *
 * Función PURA: recibe el dato y decide. La UI y la reconstrucción de perfiles
 * guardados usan esta misma función, para que no puedan divergir.
 */
export const isDenied = (info: AntiCheatInfo | null | undefined): boolean =>
  (info?.status ?? '').trim().toLowerCase() === 'denied';

/**
 * Texto único del bloqueo, para que la tarjeta, la caja del comando y el
 * portapapeles digan exactamente lo mismo.
 */
export function deniedReason(info: AntiCheatInfo | null | undefined): string {
  const cheats = antiCheatsLabel(info);
  const usa = cheats ? ` (${cheats})` : '';
  return `Anti-cheat denegado${usa}: el juego no va a funcionar en Linux y la app no genera comandos para él.`;
}

/**
 * Marca de un perfil bloqueado. Vive aquí y no en `useProfiles` para que el texto
 * del bloqueo exista en un solo sitio y el marcador no pueda quedar desincronizado
 * con el mensaje.
 */
export function deniedCommand(appid: number): string {
  return `Bloqueado por anti-cheat (AppID ${appid}): no hay comando de lanzamiento.`;
}

/** ¿Este texto (que iba a ser un comando) es en realidad un bloqueo? */
export const isDeniedCommand = (text: string): boolean =>
  text.startsWith('Bloqueado por anti-cheat');

/** "Easy Anti-Cheat + BattlEye", o `null` si la fuente no los lista. */
export function antiCheatsLabel(info: AntiCheatInfo | null | undefined): string | null {
  const list = info?.anticheats ?? [];
  return list.length > 0 ? list.join(' + ') : null;
}
