import { useEffect, useId, useRef, type ReactNode } from 'react';
import { useIdioma } from '../i18n/ContextoIdioma';
import type { LanguagePreference } from '../i18n/idioma';
import type { ControlObservador } from '../hooks/useObservador';
import { Toggle } from './Toggle';

function Aviso({ children, detalle, tituloDetalle }: {
  children: ReactNode;
  detalle?: string;
  tituloDetalle: string;
}) {
  return (
    <div className="rounded-lg border border-[var(--caution)] p-3 text-sm text-[var(--text)]">
      <p role="alert">{children}</p>
      {detalle !== undefined && (
        <details className="mt-2 text-xs break-words">
          <summary className="cursor-pointer">{tituloDetalle}</summary>
          <p className="mt-1 whitespace-pre-wrap">{detalle}</p>
        </details>
      )}
    </div>
  );
}

export function SettingsView({ observador }: { observador: ControlObservador }) {
  const { t, preference, persistence, setPreference } = useIdioma();
  const radios = useId();
  const titulo = useRef<HTMLHeadingElement>(null);
  // Al aceptar la navegación (también tras guardar), el nuevo destino recibe el foco.
  // No se repite al cambiar de idioma ni durante las consultas del observador.
  useEffect(() => {
    titulo.current?.scrollIntoView?.({ block: 'start', behavior: 'auto' });
    titulo.current?.focus({ preventScroll: true });
  }, []);
  const opciones: { value: LanguagePreference; label: string; lang?: string }[] = [
    { value: 'auto', label: t('settings.automatic') },
    { value: 'es', label: 'Español', lang: 'es' },
    { value: 'en', label: 'English', lang: 'en' },
  ];
  const { estado, errorPreferencia, errorLectura, errorCambio, cambiando, cambiar, consultar } = observador;
  const estadoDesconocido = estado === null;
  const reintentar = (estadoActual: boolean) => { void cambiar(estadoActual); };
  const detalle = t('observer.diagnostic');
  return (
    <div className="max-w-6xl mx-auto space-y-6">
      <h2 ref={titulo} tabIndex={-1} className="text-xl font-bold focus-visible:outline focus-visible:outline-2 focus-visible:outline-[var(--action)]">
        {t('settings.title')}
      </h2>
      <section className="rounded-xl bg-[var(--card)] border border-[var(--border)] p-4 sm:p-6 space-y-4">
        <h3 id={`${radios}-title`} className="text-base font-semibold">{t('settings.language')}</h3>
        <fieldset aria-labelledby={`${radios}-title`} className="min-w-0 m-0 border-0 p-0 space-y-3">
          <p className="text-sm text-[var(--text-muted)]">{t('settings.languageDescription')}</p>
          {opciones.map(({ value, label, lang }) => (
            <label key={value} className="flex items-center gap-3 text-sm cursor-pointer py-1">
              <input
                type="radio"
                name={radios}
                value={value}
                checked={preference === value}
                onChange={() => setPreference(value)}
                className="accent-[var(--action)] focus-visible:ring-2 focus-visible:ring-[var(--action)]"
              />
              <span lang={lang}>{label}</span>
            </label>
          ))}
          {(persistence === 'unavailable' || persistence === 'invalid') && (
            <>
              <Aviso tituloDetalle={detalle}>
                {t(persistence === 'invalid' ? 'settings.languageInvalid' : 'settings.languageUnavailable')}
              </Aviso>
              <button type="button" className="text-sm text-[var(--action)] underline" onClick={() => setPreference(preference)}>
                {t('settings.retryLanguage')}
              </button>
            </>
          )}
        </fieldset>
      </section>
      <section className="rounded-xl bg-[var(--card)] border border-[var(--border)] p-4 sm:p-6 space-y-4">
        <h3 className="text-base font-semibold">{t('observer.title')}</h3>
        <div className="flex items-center justify-between gap-4">
          <div className="min-w-0 space-y-1">
            <p className="text-sm font-medium">{t('observer.control')}</p>
            <p className="text-sm text-[var(--text-muted)]">{t('observer.description')}</p>
          </div>
          <Toggle
            checked={estado?.activo ?? false}
            disabled={estadoDesconocido || cambiando}
            onChange={(activo) => void cambiar(activo)}
            label={t('observer.control')}
            carrilActivo="bg-[var(--toggle-on-observer)]"
          />
        </div>
        <p className="text-sm text-[var(--text-muted)]">{t('observer.consequences')}</p>
        {/* Región estable para lectores de pantalla: no altera el tamaño de la tarjeta. */}
        <p role="status" className="sr-only">
          {cambiando ? t('observer.changing') :
            estadoDesconocido && errorLectura === null ? t('observer.loading') : ''}
        </p>
        {estado?.activo && estado.error !== null && (
          <Aviso tituloDetalle={detalle} detalle={estado.error}>{t('observer.runtimeError')}</Aviso>
        )}
        {errorPreferencia !== null && (
          <Aviso tituloDetalle={detalle} detalle={errorPreferencia.detalle}>
            {t(errorPreferencia.tipo === 'lectura' ? 'observer.preferenceReadError' : 'observer.preferenceWriteError')}
          </Aviso>
        )}
        {errorCambio !== null && (
          <Aviso tituloDetalle={detalle} detalle={errorCambio}>{t('observer.changeError')}</Aviso>
        )}
        {errorLectura !== null && (
          <>
            <Aviso tituloDetalle={detalle} detalle={errorLectura}>{t('observer.readError')}</Aviso>
            <button type="button" disabled={cambiando} className="text-sm text-[var(--action)] underline disabled:opacity-50" onClick={consultar}>
              {t('observer.retryRead')}
            </button>
          </>
        )}
        {estado !== null && (errorPreferencia !== null || errorCambio !== null) && (
          <button type="button" disabled={cambiando} className="text-sm text-[var(--action)] underline disabled:opacity-50" onClick={() => reintentar(estado.activo)}>
            {t('observer.retryPreference')}
          </button>
        )}
      </section>
    </div>
  );
}
