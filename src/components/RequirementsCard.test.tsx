import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, describe, expect, it } from 'vitest';
import { act, cleanup, fireEvent, screen, within } from '@testing-library/react';
import { RequirementsCard, requirementsHeadline } from './RequirementsCard';
import type { RequirementCheck, RequirementsReport, RequirementVerdict } from '../lib/types';

const render = prepararRenderConIdioma();

afterEach(cleanup);

function check(over: Partial<RequirementCheck> = {}): RequirementCheck {
  return {
    kind: 'ram',
    tier: 'minimum',
    required: '12 GB RAM',
    actual: '16 GB',
    verdict: 'ok',
    detail: 'El juego pide 12 GB RAM y tienes 16 GB',
    ...over,
  };
}

function report(over: Partial<RequirementsReport> = {}): RequirementsReport {
  return {
    checks: [check()],
    overall: 'ok',
    proton_margin: 10,
    margin_note: 'Estos requisitos son de Windows. En Linux con Proton se pide un 10 % más de margen.',
    raw: [],
    ...over,
  };
}

describe('RequirementsCard', () => {
  it('[SEG-06] RAM desconocida no muestra cumplimiento ni incumplimiento global', () => {
    render(<RequirementsCard report={report({
      overall: 'unknown',
      checks: [
        check({ actual: '', verdict: 'unknown', detail: 'No se ha podido determinar la RAM del equipo.' }),
        check({ kind: 'storage', required: '20 GB', actual: '100 GB', verdict: 'ok', detail: 'El juego pide 20 GB y tienes 100 GB' }),
      ],
    })} />);
    expect(screen.getByText('Sin dato')).toBeTruthy();
    expect(screen.getByText('No se ha podido determinar la RAM del equipo.')).toBeTruthy();
    expect(screen.getByText('Cumple')).toBeTruthy();
    expect(screen.queryByText('Tu equipo supera el mínimo de Steam')).toBeNull();
    expect(screen.queryByText('Llegas al mínimo, pero justo')).toBeNull();
    expect(screen.queryByText('Tu equipo no llega al mínimo de Steam')).toBeNull();
    expect(screen.queryByText(/→ 0(?:\.0)? GB/)).toBeNull();
  });

  it('[SEG-06] RAM desconocida no oculta un incumplimiento acreditado', () => {
    render(<RequirementsCard report={report({
      overall: 'fail',
      checks: [
        check({ actual: '', verdict: 'unknown', detail: 'No se ha podido determinar la RAM del equipo.' }),
        check({ kind: 'storage', required: '20 GB', actual: '5 GB', verdict: 'fail', detail: 'El juego pide 20 GB y tienes 5 GB.' }),
      ],
    })} />);
    expect(screen.getByText('Tu equipo no llega al mínimo de Steam')).toBeTruthy();
    expect(screen.getByText('Sin dato')).toBeTruthy();
    expect(screen.getByText('No cumple')).toBeTruthy();
  });

  it('dice en voz alta cuando el equipo no llega al mínimo', () => {
    render(
      <RequirementsCard
        report={report({
          overall: 'fail',
          checks: [check({ verdict: 'fail', actual: '8 GB', detail: 'El juego pide 12 GB RAM y tienes 8 GB.' })],
        })}
      />
    );

    expect(screen.getByText('Tu equipo no llega al mínimo de Steam')).toBeTruthy();
    expect(screen.getByText('No cumple')).toBeTruthy();
    expect(screen.getByText(/pide 12 GB RAM/)).toBeTruthy();
  });

  it('avisa cuando va justo, sin decir que falla', () => {
    render(
      <RequirementsCard
        report={report({ overall: 'tight', checks: [check({ verdict: 'tight', detail: 'justo. Baja la calidad.' })] })}
      />
    );

    expect(screen.getByText('Llegas al mínimo, pero justo')).toBeTruthy();
    expect(screen.getByText('Justo')).toBeTruthy();
  });

  it('muestra siempre el aviso del margen de Proton', () => {
    render(<RequirementsCard report={report()} />);

    expect(screen.getByText(/requisitos son de Windows/)).toBeTruthy();
  });

  it('sin requisitos publicados no dice que cumples', () => {
    render(<RequirementsCard report={report({ checks: [], overall: 'unknown' })} />);

    expect(screen.getByText(/No se han podido leer requisitos/)).toBeTruthy();
    expect(screen.queryByText(/supera el mínimo/)).toBeNull();
  });

  it("la GPU ahora si da veredicto cuando se puede comparar", () => {
    render(
      <RequirementsCard
        report={report({
          overall: "ok",
          checks: [
            check({
              kind: "gpu",
              verdict: "ok",
              required: "RX 5600 XT",
              actual: "RX 6800 XT",
              detail: "El juego pide una RX 5600 XT como mínimo y tu RX 6800 XT rinde un 128 % más.",
            }),
          ],
          raw: [{ tier: "minimum", kind: "gpu", text: "RTX 2060, RX 5600 XT" }],
        })}
      />
    );

    expect(screen.getByText("RX 5600 XT")).toBeTruthy();
    expect(screen.getByText("Cumple")).toBeTruthy();
    expect(screen.getByText(/rinde un 128 % más/)).toBeTruthy();
  });

  it("la fila de CPU/GPU es una nota, no un sin dato", () => {
    render(
      <RequirementsCard
        report={report({
          overall: "unknown",
          checks: [
            check({
              kind: "hardware",
              verdict: "unknown",
              required: "CPU: i5-8400 · GPU: RTX 2060",
              actual: "AMD Radeon RX 6800 XT · 6 nucleos / 12 hilos",
              detail: "Comparalo a mano.",
            }),
          ],
        })}
      />
    );

    expect(screen.getByText(/CPU: i5-8400/)).toBeTruthy();
    // Sin badge: "Sin dato" haria pensar que la app ha fallado.
    expect(screen.queryByText("Sin dato")).toBeNull();
  });

  it("avisa cuando Steam solo publica pocos campos", () => {
    // Con 2 checks la tarjeta parecia rota; hay que decir que Steam no da mas.
    render(
      <RequirementsCard
        report={report({
          overall: "unknown",
          checks: [check({ kind: "cpu", verdict: "unknown" }), check({ kind: "storage", verdict: "ok" })],
          raw: [
            { tier: "minimum", kind: "cpu", text: "i5" },
            { tier: "minimum", kind: "storage", text: "90 MB" },
          ],
        })}
      />
    );

    expect(screen.getByText(/Steam solo publica 2 datos de sistema/)).toBeTruthy();
  });

  it("no avisa de pocos campos cuando hay datos suficientes", () => {
    render(
      <RequirementsCard
        report={report({
          checks: [
            check({ kind: "os", verdict: "unknown" }),
            check({ kind: "cpu", verdict: "unknown" }),
            check({ kind: "gpu", verdict: "unknown" }),
            check({ kind: "ram", verdict: "ok" }),
          ],
          raw: [
            { tier: "minimum", kind: "os", text: "Windows 10" },
            { tier: "minimum", kind: "cpu", text: "i5" },
            { tier: "minimum", kind: "gpu", text: "RTX 2060" },
            { tier: "minimum", kind: "ram", text: "16 GB" },
          ],
        })}
      />
    );

    expect(screen.queryByText(/Steam solo publica/)).toBeNull();
  });

  it('distingue "cargando" de "sin datos"', () => {
    render(<RequirementsCard report={null} loading />);

    expect(screen.getByText(/Comprobando contra tu hardware/)).toBeTruthy();
    expect(screen.queryByText(/No se han podido leer requisitos/)).toBeNull();
  });

  it('enseña el error de red en vez de un veredicto', () => {
    render(<RequirementsCard report={null} error="sin conexión con Steam" />);

    expect(screen.getByText(/No se pudieron leer los requisitos: sin conexión con Steam/)).toBeTruthy();
  });

  it('una iGPU sin VRAM sale como "Sin dato", no como fallo', () => {
    render(
      <RequirementsCard
        report={report({
          overall: 'unknown',
          checks: [check({ kind: 'vram', required: '4 GB', actual: 'VRAM compartida', verdict: 'unknown' })],
        })}
      />
    );

    expect(screen.getByText('Sin dato')).toBeTruthy();
  });
});

describe('requirementsHeadline', () => {
  it('no inventa titular cuando no hay veredicto', () => {
    expect(requirementsHeadline('unknown')).toBeNull();
  });

  it('cada veredicto tiene su frase', () => {
    const seen = new Set<string>();
    for (const v of ['ok', 'tight', 'fail'] as RequirementVerdict[]) {
      const h = requirementsHeadline(v);
      expect(h).toBeTruthy();
      seen.add(h!);
    }
    expect(seen.size).toBe(3);
  });
});

describe('RequirementsCard: la CPU se compara como la GPU', () => {
  it('muestra el veredicto de la CPU, no una nota de «compáralo a mano»', () => {
    render(
      <RequirementsCard
        report={report({
          overall: 'tight',
          checks: [
            check({
              kind: 'cpu',
              tier: 'minimum',
              verdict: 'tight',
              required: 'i5-8400',
              actual: 'Ryzen 5 3600',
              detail: 'Tu Ryzen 5 3600 rinde un 4 % más por núcleo que el i5-8400 que pide, pero sin el margen extra de Proton.',
            }),
          ],
        })}
      />
    );

    // El modelo del equipo solo aparece con veredicto (antes el componente ni lo
    // pintaba, asi que un "Cumple" de CPU no decia con que comparaba).
    expect(screen.getByText('i5-8400')).toBeTruthy();
    // El modelo sale dos veces: en la fila (con flecha) y en el detalle.
    expect(screen.getAllByText(/Ryzen 5 3600/).length).toBeGreaterThan(0);
    expect(screen.getByText('Justo')).toBeTruthy();
    expect(screen.getByText(/por núcleo/)).toBeTruthy();
  });
});

describe('[8E-C] requisitos bilingües', () => {
  it('mantiene SEG-06 y presenta los recomendados originales sin evaluarlos', () => {
    const data = report({
      overall: 'unknown',
      checks: [
        check({ actual: '', verdict: 'unknown', detail: 'No se ha podido determinar la RAM del equipo.' }),
        check({ kind: 'storage', required: '20 GB', actual: '100 GB', verdict: 'ok', detail: 'Detalle original {count}' }),
      ],
      raw: [
        { tier: 'minimum', kind: 'ram', text: '12 GB RAM' },
        { tier: 'recommended', kind: 'gpu', text: 'NVIDIA RTX 3060 {raw}' },
        { tier: 'recommended', kind: 'cpu', text: 'AMD Ryzen 5 5600X' },
      ],
    });
    const original = JSON.stringify(data);
    const { store } = render(<RequirementsCard report={data} />);
    expect(screen.getByText('Sin dato')).toBeTruthy();
    expect(screen.getByText('Cumple')).toBeTruthy();
    expect(screen.getByText(/Steam solo publica 1 dato de sistema/)).toBeTruthy();
    const summary = screen.getByText('Requisitos recomendados');
    const details = summary.closest('details')!;
    expect(details.open).toBe(false);
    fireEvent.click(summary);
    act(() => store.setPreference('en'));
    expect(screen.getByRole('heading', { name: 'System requirements' })).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'Minimum requirements' })).toBeTruthy();
    expect(screen.getByText('No data')).toBeTruthy();
    expect(screen.getByText('Meets requirement')).toBeTruthy();
    expect(screen.queryByText('Your hardware exceeds the Steam minimum requirements')).toBeNull();
    expect(screen.getByText('No se ha podido determinar la RAM del equipo.')).toBeTruthy();
    expect(screen.getByText('Detalle original {count}')).toBeTruthy();
    expect(screen.getByText(data.margin_note)).toBeTruthy();
    expect(screen.getByText(/Steam only publishes 1 system requirement/)).toBeTruthy();
    expect(screen.getByText('Recommended requirements')).toBe(summary);
    expect(details.open).toBe(true);
    expect(within(details).getByText('Information published by Steam, not evaluated against your hardware.')).toBeTruthy();
    expect(within(details).getByText('Graphics:')).toBeTruthy();
    expect(within(details).getByText('Processor:')).toBeTruthy();
    expect(within(details).getByText('NVIDIA RTX 3060 {raw}')).toBeTruthy();
    expect(within(details).getByText('AMD Ryzen 5 5600X')).toBeTruthy();
    expect(within(details).queryByText('Meets requirement')).toBeNull();
    expect(JSON.stringify(data)).toBe(original);
    act(() => store.setPreference('es'));
    expect(screen.getByText('Requisitos recomendados')).toBe(summary);
    expect(details.open).toBe(true);
  });

  it.each([
    ['ok', 'Meets requirement', 'Your hardware exceeds the Steam minimum requirements'],
    ['tight', 'Just meets requirement', 'You meet the minimum requirements, but only just'],
    ['fail', 'Does not meet requirement', 'Your hardware does not meet the Steam minimum requirements'],
  ] as const)('conserva veredicto %s y lo localiza', (verdict, badge, headline) => {
    const { store } = render(<RequirementsCard report={report({ overall: verdict, checks: [check({ verdict })] })} />);
    act(() => store.setPreference('en'));
    expect(screen.getByText(badge)).toBeTruthy();
    expect(screen.getByText(headline)).toBeTruthy();
  });

  it('los datos publicados sin evaluación no se confunden con una ausencia de requisitos', () => {
    const data = report({ checks: [], overall: 'unknown', raw: [
      { tier: 'minimum', kind: 'cpu', text: 'CPU sin tabla' },
      { tier: 'recommended', kind: 'ram', text: '16 GB RAM' },
    ] });
    const { store } = render(<RequirementsCard report={data} />);
    act(() => store.setPreference('en'));
    expect(screen.getByText(/Requirements are available, but a minimum-requirements evaluation could not be made/)).toBeTruthy();
    expect(screen.getByText('Minimum requirements')).toBeTruthy();
    expect(screen.getByText('Recommended requirements')).toBeTruthy();
    expect(screen.getByText('CPU sin tabla')).toBeTruthy();
    expect(screen.getByText('16 GB RAM')).toBeTruthy();
    expect(screen.queryByText('Meets requirement')).toBeNull();
    expect(screen.queryByText(/Your hardware exceeds/)).toBeNull();
  });

  it('distingue carga, error original y ausencia en ambos idiomas', () => {
    const { store, rerender } = render(<RequirementsCard report={null} loading />);
    expect(screen.getByText('Comprobando contra tu hardware…')).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByText('Checking against your hardware…')).toBeTruthy();
    const error = 'Rust: fallo de lectura {detail}';
    rerender(<RequirementsCard report={null} error={error} />);
    expect(screen.getByText(`Could not read the requirements: ${error}`)).toBeTruthy();
    act(() => store.setPreference('es'));
    expect(screen.getByText(`No se pudieron leer los requisitos: ${error}`)).toBeTruthy();
    rerender(<RequirementsCard report={null} />);
    expect(screen.getByText(/No se han podido leer requisitos/)).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByText(/Could not read system requirements for this game/)).toBeTruthy();
  });
});
