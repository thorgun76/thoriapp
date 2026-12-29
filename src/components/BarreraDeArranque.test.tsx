import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, render, screen } from "@testing-library/react";
import { createRoot } from "react-dom/client";
import { BarreraDeArranque } from "./BarreraDeArranque";
import { ProveedorIdioma } from "../i18n/ContextoIdioma";
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from "../i18n/idioma";

let originalLang: string;
beforeEach(() => { originalLang = document.documentElement.lang; localStorage.clear(); });

afterEach(() => { cleanup(); vi.restoreAllMocks(); localStorage.clear(); document.documentElement.lang = originalLang; });

function Rompe(): JSX.Element { throw new Error("fallo de montaje"); }

describe("UX-06: montaje principal", () => {
  it("monta la interfaz sin retirar la capa corporativa independiente", () => {
    const contenedor = document.createElement("div");
    const capa = document.createElement("div");
    capa.setAttribute("role", "status");
    document.body.append(capa);
    document.body.append(contenedor);
    const root = createRoot(contenedor);
    try {
      act(() => root.render(<ProveedorIdioma store={createLanguageStore()}><BarreraDeArranque><p>Interfaz</p></BarreraDeArranque></ProveedorIdioma>));
      expect(capa.isConnected).toBe(true);
      expect(contenedor.textContent).toBe("Interfaz");
    } finally {
      act(() => root.unmount());
      contenedor.remove();
      capa.remove();
    }
  });

  it.each([
    ["es", "No se pudo mostrar Thoriapp. Cierra y vuelve a abrir la aplicación."],
    ["en", "Could not display Thoriapp. Close and reopen the application."],
  ])("muestra un error visible localizado (%s) y registra el fallo de render", (language, message) => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, language);
    const store = createLanguageStore();
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    const error = vi.fn();
    render(<ProveedorIdioma store={store}><BarreraDeArranque onError={error}><Rompe /></BarreraDeArranque></ProveedorIdioma>);
    expect(error).toHaveBeenCalled();
    expect(screen.getByRole("alert").textContent).toBe(message);
    expect(log).toHaveBeenCalledWith(expect.stringContaining("interfaz principal"), expect.any(Error), expect.anything());
  });
});
