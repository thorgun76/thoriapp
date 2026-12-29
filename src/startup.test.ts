import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import html from "../index.html?raw";
import { LANGUAGE_STORAGE_KEY, type LanguageStore } from "./i18n/idioma";

let originalLang: string;
beforeEach(() => {
  originalLang = document.documentElement.lang;
  localStorage.clear();
});

function preparar() {
  const documento = new DOMParser().parseFromString(html, "text/html");
  document.body.innerHTML = documento.body.innerHTML;
}

afterEach(() => {
  document.body.replaceChildren();
  vi.doUnmock("./main");
  vi.resetModules();
  vi.restoreAllMocks();
  localStorage.clear();
  document.documentElement.lang = originalLang;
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

  it.each([
    ["es", "No se pudo iniciar Thoriapp. Cierra y vuelve a abrir la aplicación."],
    ["en", "Could not start Thoriapp. Close and reopen the application."],
  ])("sustituye el arranque por un aviso localizado (%s) si falla la carga de módulos", async (language, message) => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, language);
    preparar();
    const error = new Error("módulo no disponible");
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    vi.doMock("./main", () => { throw error; });
    await import("./startup");
    await vi.waitFor(() => expect(document.querySelector("#root [role=alert]")).not.toBeNull());
    expect(document.querySelector("#root [role=alert]")?.textContent).toBe(message);
    expect(document.documentElement.lang).toBe(language);
    expect(document.querySelector("#arranque-corporativo")).toBeNull();
    expect(document.getElementById("root")?.hasAttribute("inert")).toBe(false);
    expect(log).toHaveBeenCalled();
  });

  it.each([
    ["es", "Iniciando Thoriapp"], ["en", "Starting Thoriapp"],
  ])("localiza antes de importar React (%s) y entrega la misma instancia", async (language, label) => {
    preparar();
    localStorage.setItem(LANGUAGE_STORAGE_KEY, language);
    const imagen = document.querySelector<HTMLImageElement>("#arranque-corporativo img")!;
    Object.defineProperty(imagen, "complete", { value: false });
    const montar = vi.fn((_montada: () => void, _error: () => void, _store: LanguageStore) => {});
    const antesDeImportar = vi.fn(() => {
      expect(document.documentElement.lang).toBe(language);
      expect(document.getElementById("arranque-corporativo")?.getAttribute("aria-label")).toBe(label);
      // Si main releyera el almacenamiento, obtendría otra preferencia.
      localStorage.setItem(LANGUAGE_STORAGE_KEY, language === "es" ? "en" : "es");
    });
    vi.doMock("./main", () => { antesDeImportar(); return { montar }; });
    await import("./startup");
    await vi.waitFor(() => expect(montar).toHaveBeenCalledTimes(1));
    expect(antesDeImportar).toHaveBeenCalledTimes(1);
    const [, error, store] = montar.mock.calls[0];
    expect(store.getSnapshot().language).toBe(language);
    error();
  });

  it("carga main aunque acceder a localStorage lance una excepción", async () => {
    preparar();
    vi.spyOn(window, "localStorage", "get").mockImplementation(() => { throw new Error("denegado"); });
    vi.spyOn(navigator, "languages", "get").mockReturnValue(["en-US"]);
    const montar = vi.fn((_montada: () => void, _error: () => void, _store: LanguageStore) => {});
    vi.doMock("./main", () => ({ montar }));
    await import("./startup");
    await vi.waitFor(() => expect(montar).toHaveBeenCalledTimes(1));
    const [, error, store] = montar.mock.calls[0];
    expect(store.getSnapshot()).toEqual({ preference: "auto", language: "en", persistence: "unavailable" });
    error();
  });

  it("mantiene el nombre accesible de la capa coherente mientras sigue visible", async () => {
    preparar();
    localStorage.setItem(LANGUAGE_STORAGE_KEY, "es");
    const imagen = document.querySelector<HTMLImageElement>("#arranque-corporativo img")!;
    Object.defineProperty(imagen, "complete", { value: false });
    const montar = vi.fn((_montada: () => void, _error: () => void, _store: LanguageStore) => {});
    vi.doMock("./main", () => ({ montar }));
    await import("./startup");
    await vi.waitFor(() => expect(montar).toHaveBeenCalledTimes(1));
    const [, error, store] = montar.mock.calls[0];
    store.setPreference("en");
    expect(document.getElementById("arranque-corporativo")?.getAttribute("aria-label")).toBe("Starting Thoriapp");
    error();
    store.setPreference("es");
    expect(document.getElementById("arranque-corporativo")).toBeNull();
  });
});
