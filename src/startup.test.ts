import { afterEach, describe, expect, it, vi } from "vitest";
import html from "../index.html?raw";

function preparar() {
  const documento = new DOMParser().parseFromString(html, "text/html");
  document.body.innerHTML = documento.body.innerHTML;
}

afterEach(() => {
  document.body.replaceChildren();
  vi.doUnmock("./main");
  vi.resetModules();
  vi.restoreAllMocks();
});

describe("UX-06: arranque corporativo", () => {
  it("presenta el recurso local antes de ejecutar JavaScript", () => {
    preparar();
    const imagen = document.querySelector("#arranque-corporativo[role=status] img");
    expect(imagen?.getAttribute("src")).toBe("/src/assets/thoriapp-startup.webp");
    expect(html).toContain('src="/src/startup.ts"');
    expect(html).not.toContain("/vite.svg");
  });

  it("inicia el montaje sin esperar a la carga de la imagen", async () => {
    preparar();
    const imagen = document.querySelector<HTMLImageElement>("#arranque-corporativo img")!;
    Object.defineProperty(imagen, "complete", { value: false });
    const montar = vi.fn((_montada: () => void, _error: () => void) => {});
    vi.doMock("./main", () => ({ montar }));
    await import("./startup");
    await vi.waitFor(() => expect(montar).toHaveBeenCalledTimes(1));
    expect(document.getElementById("arranque-corporativo")).not.toBeNull();
    const [, error] = montar.mock.calls[0];
    error();
    expect(document.getElementById("arranque-corporativo")).toBeNull();
  });

  it("sustituye el arranque por un aviso si falla la carga de módulos", async () => {
    preparar();
    const error = new Error("módulo no disponible");
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    vi.doMock("./main", () => { throw error; });
    await import("./startup");
    await vi.waitFor(() => expect(document.querySelector("#root [role=alert]")).not.toBeNull());
    expect(document.querySelector("#arranque-corporativo")).toBeNull();
    expect(document.getElementById("root")?.hasAttribute("inert")).toBe(false);
    expect(log).toHaveBeenCalled();
  });
});
