import { Component, type ErrorInfo, type ReactNode } from "react";

// A diferencia de la barrera de una ficha, aquí no se puede afirmar que el
// resto de la interfaz sigue disponible. No se reintenta automáticamente.
export class BarreraDeArranque extends Component<
  { children: ReactNode; onError?: () => void },
  { error: boolean }
> {
  state = { error: false };

  static getDerivedStateFromError() {
    return { error: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    this.props.onError?.();
    console.error("[Thoriapp] Fallo de renderizado de la interfaz principal:", error, info);
  }

  render() {
    if (this.state.error) {
      return (
        <p className="arranque-error" role="alert">
          No se pudo mostrar Thoriapp. Cierra y vuelve a abrir la aplicación.
        </p>
      );
    }
    return this.props.children;
  }
}
