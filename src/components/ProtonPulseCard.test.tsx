import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, screen } from '@testing-library/react';
import { ProtonPulseCard, protonPulseHeadline } from './ProtonPulseCard';
import type { ProtonPulseSummary } from '../lib/types';

const render = prepararRenderConIdioma();

afterEach(cleanup);

function makeSummary(overrides: Partial<ProtonPulseSummary> = {}): ProtonPulseSummary {
  return {
    vendor: 'amd',
    total: 40,
    matching: 12,
    good: 9,
    borked: 1,
    same_family: 5,
    reports: [
      {
        gpu: 'AMD Radeon RX 6800 XT (RADV NAVI21)',
        rating: 'platinum',
        proton_version: '10.0-3',
        launch_options: 'PROTON_FSR4_UPGRADE=1 %command%',
      },
      {
        gpu: 'AMD Radeon RX 6700 XT',
        rating: 'gold',
        proton_version: '9.0-4',
      },
    ],
    ...overrides,
  };
}

function renderCard(
  summary: ProtonPulseSummary | null,
  props: { loading?: boolean; onCopyOptions?: (o: string) => void } = {}
) {
  return render(
    <ProtonPulseCard
      summary={summary}
      loading={props.loading}
      onCopyOptions={props.onCopyOptions ?? vi.fn()}
    />
  );
}

describe('protonPulseHeadline: no afirma más de lo que dicen los datos', () => {
  it('un solo reporte se presenta como anécdota', () => {
    expect(protonPulseHeadline(makeSummary({ matching: 1, good: 1 }))).toMatch(/anécdota/);
  });

  it('avisa cuando la mayoría dice que no arranca', () => {
    expect(protonPulseHeadline(makeSummary({ matching: 10, good: 2, borked: 6 }))).toMatch(
      /no arranca/
    );
  });

  it('con todos buenos lo dice, pero con el número delante', () => {
    expect(protonPulseHeadline(makeSummary({ matching: 6, good: 6, borked: 0 }))).toBe(
      '6 reportes en AMD, todos entre platino y oro.'
    );
  });

  it('mezcla de notas: da el recuento, no un veredicto', () => {
    expect(protonPulseHeadline(makeSummary({ matching: 12, good: 9 }))).toBe(
      '9 de 12 reportes en AMD están entre platino y oro.'
    );
  });

  it('sin vendor conocido habla «en general»', () => {
    expect(protonPulseHeadline(makeSummary({ vendor: null }))).toContain('en general');
  });
});

describe('ProtonPulseCard', () => {
  it('sin reportes no pinta nada (ni un «0 reportes» que parezca un error)', () => {
    const { container } = renderCard(null);
    expect(container.innerHTML).toBe('');
  });

  it('muestra los reportes con su GPU, nota y versión de Proton', () => {
    renderCard(makeSummary());

    expect(screen.getByText('Reportes de Proton Pulse')).toBeTruthy();
    expect(screen.getByText(/RX 6800 XT/)).toBeTruthy();
    expect(screen.getByText(/Platino/)).toBeTruthy();
    expect(screen.getByText(/Proton 10.0-3/)).toBeTruthy();
    // Y el recuento total, para saber de qué tamaño es la muestra.
    expect(screen.getByText(/40 reportes del juego en total/)).toBeTruthy();
  });

  it('deja claro que los reportes son de otros y no una recomendación', () => {
    renderCard(makeSummary());
    expect(screen.getByText(/no una recomendación de esta app/)).toBeTruthy();
  });

  it('copia las opciones de lanzamiento de un reporte, tal cual', () => {
    const onCopyOptions = vi.fn();
    renderCard(makeSummary(), { onCopyOptions });

    fireEvent.click(screen.getByTitle(/Copiar estas opciones/));

    // Literal: fusionarlas con el comando actual daría dos `%command%`.
    expect(onCopyOptions).toHaveBeenCalledWith('PROTON_FSR4_UPGRADE=1 %command%');
  });

  it('no ofrece copiar opciones de reportes que no las traen', () => {
    renderCard(makeSummary({ reports: [makeSummary().reports[1]] }));
    expect(screen.queryByTitle(/Copiar estas opciones/)).toBeNull();
  });

  it('mientras busca dice que está buscando, no que no hay', () => {
    renderCard(null, { loading: true });
    expect(screen.getByText(/Buscando reportes de tu GPU/)).toBeTruthy();
  });

  it('lista como máximo 4 reportes', () => {
    const reports = Array.from({ length: 9 }, (_, i) => ({
      gpu: `AMD Radeon RX 7${i}00 XT`,
      rating: 'gold',
      proton_version: '10',
    }));
    renderCard(makeSummary({ reports, matching: 9, good: 9 }));
    expect(screen.getAllByText(/AMD Radeon RX/).length).toBe(4);
  });
});

describe('[8E-C] Proton Pulse bilingüe', () => {
  it('formatea recuentos, mantiene los reportes y copia el comando literal', () => {
    const summary = makeSummary({ total: 15000, matching: 12000, good: 9000 });
    const original = JSON.stringify(summary);
    const onCopyOptions = vi.fn();
    const { store } = renderCard(summary, { onCopyOptions });
    const copy = screen.getByRole('button', { name: 'Copiar estas opciones de lanzamiento' });
    expect(screen.getByText(/15\.000 reportes del juego en total/)).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('heading', { name: 'Proton Pulse reports' })).toBeTruthy();
    expect(screen.getByText('9,000 of 12,000 reports on AMD are platinum or gold.')).toBeTruthy();
    expect(screen.getByText(/15,000 reports for the game in total, 12,000 with AMD graphics/)).toBeTruthy();
    expect(screen.getByText('Platinum')).toBeTruthy();
    expect(screen.getByText(/AMD Radeon RX 6800 XT \(RADV NAVI21\)/)).toBeTruthy();
    expect(screen.getByText(/Proton 10.0-3/)).toBeTruthy();
    expect(screen.getByText(/not a recommendation from this app/)).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Copy these launch options' })).toBe(copy);
    fireEvent.click(copy);
    expect(onCopyOptions).toHaveBeenCalledWith('PROTON_FSR4_UPGRADE=1 %command%');
    expect(JSON.stringify(summary)).toBe(original);
  });

  it('singular y notas desconocidas no cambian su semántica', () => {
    const { store } = renderCard(makeSummary({ total: 1, matching: 1, good: 0, borked: 0, same_family: 0,
      reports: [{ gpu: 'GPU original', rating: 'constructor', proton_version: 'GE-Proton9-7' }] }));
    act(() => store.setPreference('en'));
    expect(screen.getByText('Only 1 report on AMD: treat it as anecdotal, not as evidence.')).toBeTruthy();
    expect(screen.getByText(/1 report for the game in total/)).toBeTruthy();
    expect(screen.getByText('constructor').className).toContain('text-muted');
    expect(screen.getByText(/GPU original/)).toBeTruthy();
    expect(screen.queryByRole('button')).toBeNull();
  });

  it.each([
    [{ matching: 0, good: 0, borked: 0 }, 'No reports on AMD.'],
    [{ matching: 1, good: 1, borked: 0 }, 'Only 1 report on AMD: treat it as anecdotal, not as evidence.'],
    [{ matching: 10, good: 2, borked: 6 }, 'More than half of the reports on AMD say it does not start.'],
    [{ matching: 6, good: 6, borked: 0 }, '6 reports on AMD, all platinum or gold.'],
    [{ vendor: null, matching: 12, good: 9, borked: 1 }, '9 of 12 reports in general are platinum or gold.'],
  ] as const)('mantiene los umbrales existentes con texto inglés: %j', (overrides, expected) => {
    expect(protonPulseHeadline(makeSummary(overrides), 'en')).toBe(expected);
  });
});
