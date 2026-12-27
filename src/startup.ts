import { iniciarPresentacion } from "./presentacionArranque";

const root = document.getElementById("root");
const capa = document.getElementById("arranque-corporativo");
const imagen = capa?.querySelector("img");
const presentacion = root && capa && imagen ? iniciarPresentacion(root, capa, imagen) : undefined;
function retirar() {
  presentacion?.error();
  capa?.remove();
  root?.removeAttribute("inert");
}
if (!presentacion) retirar();

void import("./main").then(({ montar }) => {
  montar(() => presentacion?.montada(), retirar);
}).catch((error: unknown) => {
  console.error("[Thoriapp] No se pudo cargar el frontend:", error);
  retirar();
  if (!root) return;
  const aviso = document.createElement("p");
  aviso.className = "arranque-error";
  aviso.setAttribute("role", "alert");
  aviso.textContent = "No se pudo iniciar Thoriapp. Cierra y vuelve a abrir la aplicación.";
  root.replaceChildren(aviso);
});
