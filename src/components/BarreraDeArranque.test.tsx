import { afterEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, render, screen } from "@testing-library/react";
import { createRoot } from "react-dom/client";
import { BarreraDeArranque } from "./BarreraDeArranque";

afterEach(() => { cleanup(); vi.restoreAllMocks(); });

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
      act(() => root.render(<BarreraDeArranque><p>Interfaz</p></BarreraDeArranque>));
      expect(capa.isConnected).toBe(true);
      expect(contenedor.textContent).toBe("Interfaz");
    } finally {
      act(() => root.unmount());
      contenedor.remove();
      capa.remove();
    }
  });

  it("muestra un error visible y registra el fallo de render", () => {
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    const error = vi.fn();
    render(<BarreraDeArranque onError={error}><Rompe /></BarreraDeArranque>);
    expect(error).toHaveBeenCalled();
    expect(screen.getByRole("alert").textContent).toContain("No se pudo mostrar Thoriapp");
    expect(log).toHaveBeenCalledWith(expect.stringContaining("interfaz principal"), expect.any(Error), expect.anything());
  });
});
