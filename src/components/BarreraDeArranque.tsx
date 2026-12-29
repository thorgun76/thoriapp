import { Component, type ErrorInfo, type ReactNode } from "react";
import { useIdioma } from "../i18n/ContextoIdioma";

type Props = { children: ReactNode; onError?: () => void };

export function BarreraDeArranque(props: Props) {
  const { t } = useIdioma();
  return <Barrera {...props} mensaje={t("startup.renderError", { app: "Thoriapp" })} />;
}

// A diferencia de la barrera de una ficha, aquí no se puede afirmar que el
// resto de la interfaz sigue disponible. No se reintenta automáticamente.
class Barrera extends Component<
  Props & { mensaje: string },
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
          {this.props.mensaje}
        </p>
      );
    }
    return this.props.children;
  }
}
