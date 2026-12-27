import React, { useLayoutEffect } from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { BarreraDeArranque } from "./components/BarreraDeArranque";
import "./index.css";

function Interfaz({ montada }: { montada: () => void }) {
  useLayoutEffect(() => { montada(); }, [montada]);
  return <App />;
}

export function montar(montada: () => void, error: () => void) {
  const root = document.getElementById("root");
  if (!root) throw new Error("No existe el contenedor principal de Thoriapp");
  ReactDOM.createRoot(root).render(
    <React.StrictMode>
      <BarreraDeArranque onError={error}>
        <Interfaz montada={montada} />
      </BarreraDeArranque>
    </React.StrictMode>,
  );
}
