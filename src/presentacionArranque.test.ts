import { afterEach, describe, expect, it, vi } from "vitest";
import { iniciarPresentacion } from "./presentacionArranque";

function preparar(completa = true, ancho = 640) {
  vi.useFakeTimers();
  vi.stubGlobal("requestAnimationFrame", (cb: FrameRequestCallback) => window.setTimeout(() => cb(0), 16));
  vi.stubGlobal("cancelAnimationFrame", (id: number) => window.clearTimeout(id));
  document.body.innerHTML = '<div id="root" inert></div><div id="capa"><img></div>';
  const root = document.getElementById("root")!;
  const capa = document.getElementById("capa")!;
  const imagen = capa.querySelector("img")!;
  Object.defineProperties(imagen, { complete: { value: completa }, naturalWidth: { value: ancho } });
  const control = iniciarPresentacion(root, capa, imagen);
  return { root, capa, imagen, control };
}
afterEach(() => {
  vi.clearAllTimers();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

describe("UX-06: presentación corporativa mínima", () => {
  it("conserva la capa 2000 ms tras dos frames aunque React monte antes", () => {
    const { root, capa, control } = preparar();
    control.montada();
    control.montada(); // StrictMode
    vi.advanceTimersByTime(32 + 1999);
    expect(capa.isConnected).toBe(true);
    expect(root.hasAttribute("inert")).toBe(true);
    vi.advanceTimersByTime(1);
    expect(capa.isConnected).toBe(false);
    expect(root.hasAttribute("inert")).toBe(false);
  });
  it("activa la aparición solo cuando la imagen está cargada", () => {
    const { imagen } = preparar(false);
    expect(imagen.classList.contains("arranque-visible")).toBe(false);
    imagen.dispatchEvent(new Event("load"));
    expect(imagen.classList.contains("arranque-visible")).toBe(true);
  });
  it("espera al montaje si el mínimo termina antes", () => {
    const { capa, control } = preparar();
    vi.advanceTimersByTime(3000);
    expect(capa.isConnected).toBe(true);
    control.montada();
    expect(capa.isConnected).toBe(false);
  });
  it("no cuenta el tiempo anterior a la carga de la imagen", () => {
    const { capa, imagen, control } = preparar(false);
    control.montada();
    vi.advanceTimersByTime(5000);
    expect(capa.isConnected).toBe(true);
    imagen.dispatchEvent(new Event("load"));
    vi.advanceTimersByTime(2031);
    expect(capa.isConnected).toBe(true);
    vi.advanceTimersByTime(1);
    expect(capa.isConnected).toBe(false);
  });
  it("retira inmediatamente la capa ante un error de frontend", () => {
    const { root, capa, control } = preparar();
    control.error();
    control.error();
    expect(capa.isConnected).toBe(false);
    expect(root.hasAttribute("inert")).toBe(false);
    expect(vi.getTimerCount()).toBe(0);
  });
  it("no bloquea el frontend si falla la imagen", () => {
    const { root, capa, imagen } = preparar(false);
    imagen.dispatchEvent(new Event("error"));
    expect(capa.isConnected).toBe(false);
    expect(root.hasAttribute("inert")).toBe(false);
  });
  it("no bloquea si la imagen ya terminó con error", () => {
    const { root, capa } = preparar(true, 0);
    expect(capa.isConnected).toBe(false);
    expect(root.hasAttribute("inert")).toBe(false);
  });
});
