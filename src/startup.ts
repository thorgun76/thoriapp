import { createLanguageStore } from "./i18n/idioma";
import { iniciarPresentacion } from "./presentacionArranque";

const idioma = createLanguageStore();
const root = document.getElementById("root");
const capa = document.getElementById("arranque-corporativo");
capa?.setAttribute("aria-label", idioma.t("startup.loading", { app: "Thoriapp" }));
// Un cambio de idioma del sistema puede llegar mientras la capa sigue visible.
const dejarDeLocalizar = idioma.subscribe(() => {
  const activa = document.getElementById("arranque-corporativo");
  if (!activa) { dejarDeLocalizar(); return; }
  activa.setAttribute("aria-label", idioma.t("startup.loading", { app: "Thoriapp" }));
});
const imagen = capa?.querySelector("img");
const presentacion = root && capa && imagen ? iniciarPresentacion(root, capa, imagen) : undefined;
function retirar() {
  dejarDeLocalizar();
  presentacion?.error();
  capa?.remove();
  root?.removeAttribute("inert");
}
if (!presentacion) retirar();

void import("./main").then(({ montar }) => {
  montar(() => presentacion?.montada(), retirar, idioma);
}).catch((error: unknown) => {
  console.error("[Thoriapp] No se pudo cargar el frontend:", error);
  retirar();
  if (!root) return;
  const aviso = document.createElement("p");
  aviso.className = "arranque-error";
  aviso.setAttribute("role", "alert");
  aviso.textContent = idioma.t("startup.loadError", { app: "Thoriapp" });
  root.replaceChildren(aviso);
});
