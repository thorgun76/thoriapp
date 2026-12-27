export const DURACION_PRESENTACION_MS = 2000;

// La carga del frontend no espera a la imagen ni al temporizador.
export function iniciarPresentacion(root: HTMLElement, capa: HTMLElement, imagen: HTMLImageElement) {
  let terminada = false;
  let montada = false;
  let minimoCumplido = false;
  let frame = 0;
  let timer = 0;

  function retirar() {
    if (terminada) return;
    terminada = true;
    imagen.removeEventListener("load", cargada);
    imagen.removeEventListener("error", retirar);
    cancelAnimationFrame(frame);
    window.clearTimeout(timer);
    capa.remove();
    root.removeAttribute("inert");
  }
  function comprobar() {
    if (montada && minimoCumplido) retirar();
  }
  function cargada() {
    if (terminada) return;
    imagen.removeEventListener("load", cargada);
    if (!imagen.naturalWidth) { retirar(); return; }
    imagen.classList.add("arranque-visible");
    // Dos frames dan una oportunidad de pintura; no certifican el compositor.
    frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => {
        timer = window.setTimeout(() => {
          minimoCumplido = true;
          comprobar();
        }, DURACION_PRESENTACION_MS);
      });
    });
  }
  imagen.addEventListener("load", cargada);
  imagen.addEventListener("error", retirar);
  if (imagen.complete) cargada();
  return {
    montada() { montada = true; comprobar(); },
    error: retirar,
  };
}
