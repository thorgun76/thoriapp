// @vitest-environment node
import { describe, expect, it, vi } from "vitest";
import html from "../index.html?raw";
import config from "../src-tauri/tauri.conf.json";

describe("UX-06: continuidad cromática", () => {
  it("limita el logotipo corporativo a 480 px y conserva su adaptación a la ventana", () => {
    const regla = html.match(/\.arranque-corporativo img\s*\{([^}]+)\}/)?.[1];
    expect(regla).toBeDefined();
    expect(regla).toMatch(/(?:^|;)\s*width:\s*480px\s*;/);
    expect(regla).toMatch(/max-width:\s*80vw\s*;/);
    expect(regla).toMatch(/max-height:\s*80vh\s*;/);
    expect(regla).toMatch(/height:\s*auto\s*;/);
    expect(regla).toMatch(/object-fit:\s*contain\s*;/);
  });

  it("aplica un fade-in de 350 ms y respeta la reducción de movimiento", () => {
    expect(html).toMatch(/\.arranque-corporativo img\s*\{\s*opacity:\s*0;\s*\}/);
    expect(html).toMatch(/img\.arranque-visible\s*\{\s*animation:\s*arranque-aparicion 350ms ease-out both;\s*\}/);
    expect(html).toMatch(/@keyframes arranque-aparicion\s*\{\s*from\s*\{\s*opacity:\s*0;\s*\}\s*to\s*\{\s*opacity:\s*1;\s*\}\s*\}/);
    expect(html).toMatch(/@media \(prefers-reduced-motion: reduce\)\s*\{\s*\.arranque-corporativo img\.arranque-visible\s*\{\s*animation:\s*none;\s*opacity:\s*1;\s*\}\s*\}/);
  });

  it("mantiene un fondo coherente en una única ventana", async () => {
    // Leer el CSS original, sin pasar por la transformación CSS de Vitest.
    // El contrato mínimo evita añadir una dependencia de tipos de Node.
    const { readFileSync } = await vi.importActual<{
      readFileSync(path: URL, encoding: "utf8"): string;
    }>("node:fs");
    const css = readFileSync(new URL("./index.css", import.meta.url), "utf8");
    expect(config.app.windows).toHaveLength(1);
    expect(config.app.windows[0].backgroundColor).toBe("#0B0E15");
    expect(html).toContain("background-color: #0B0E15");
    expect(css).toMatch(/--bg:\s*#0B0E15/i);
  });

  it("conserva un respaldo estático inglés y un noscript bilingüe con idiomas explícitos", () => {
    expect(html).toContain('<html lang="en">');
    expect(html).toContain('<span lang="es">Thoriapp necesita JavaScript para iniciarse.</span>');
    expect(html).toContain('<span lang="en">Thoriapp needs JavaScript to start.</span>');
    expect(html).toContain('aria-label="Starting Thoriapp"');
  });
});
