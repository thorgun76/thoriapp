import React, { useLayoutEffect } from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { BarreraDeArranque } from "./components/BarreraDeArranque";
import { ProveedorIdioma } from "./i18n/ContextoIdioma";
import type { LanguageStore } from "./i18n/idioma";
import "./index.css";

function Interfaz({ montada }: { montada: () => void }) {
  useLayoutEffect(() => { montada(); }, [montada]);
  return <App />;
}

export function montar(montada: () => void, error: () => void, idioma: LanguageStore) {
  const root = document.getElementById("root");
  if (!root) throw new Error("No existe el contenedor principal de Thoriapp");
  ReactDOM.createRoot(root).render(
    <React.StrictMode>
      <ProveedorIdioma store={idioma}>
        <BarreraDeArranque onError={error}>
          <Interfaz montada={montada} />
        </BarreraDeArranque>
      </ProveedorIdioma>
    </React.StrictMode>,
  );
}
