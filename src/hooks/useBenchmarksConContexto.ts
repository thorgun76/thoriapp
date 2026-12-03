import { useMemo } from 'react';
import { api } from '../lib/api';
import { MismoJuego, useBenchmarks } from './useBenchmarks';

/**
 * Lo que la interfaz sabe de la configuración **del juego abierto**.
 *
 * Es la forma que ya viajaba como prop de `BenchmarksView`; se declara aquí con nombre para
 * que la compartan esa vista y la recogida automática sin duplicar los campos.
 */
export interface ContextoDelJuegoAbierto {
  appid: number;
  gameName: string;
  perfilId: string | null;
  perfilNombre: string | null;
  comando: string;
  modoProton: boolean;
}

interface OpcionesCompartidas {
  currentAppid?: number;
  currentGameName?: string;
  currentLaunchCommand?: string;
  hayJuegoAbierto?: boolean;
  revisionMotor?: number | null;
  cambiosSinGuardar?: boolean;
  contextoDelJuegoAbierto?: ContextoDelJuegoAbierto | null;
  onNotify?: (msg: string) => void;
}

/**
 * Construye las dependencias de `useBenchmarks` (comando registrado, opciones de Steam y
 * contexto de la instantánea) a partir de lo que la interfaz sabe del juego abierto.
 *
 * Existe para que **una sola** definición de «de qué juego es esta grabación y qué
 * configuración se le puede atribuir» sirva tanto a la ventana de pruebas como a la
 * recogida automática global. Duplicarla era la vía directa a que una de las dos
 * atribuyera a una grabación el perfil de otro juego (lo que C.1.B prohíbe).
 */
export function useDependenciasDeGuardado({
  currentAppid,
  currentGameName,
  currentLaunchCommand,
  hayJuegoAbierto,
  revisionMotor,
  cambiosSinGuardar,
  contextoDelJuegoAbierto,
  onNotify,
}: OpcionesCompartidas) {
  return useMemo(
    () => ({
      currentAppid,
      currentGameName,
      currentLaunchCommand,
      // Grabación de un juego que no está abierto: se recupera el último comando que la app
      // registró para ese juego. Se pasa el nombre porque el appid del CSV llega a 0.
      comandoParaJuego: (juego: { appid: number; gameName: string }) =>
        api.ultimoComandoRegistrado(juego),
      // Lo que Steam tiene **configurado**. No es prueba de lo que se ejecutó: la lectura de
      // `LaunchOptions` no acredita ejecución.
      steamParaJuego: (juego: { appid: number; gameName: string }) =>
        api.steamLaunchOptionsParaJuego(juego).then((o) => o?.opciones ?? null),
      // Instantánea: solo se atribuye la configuración al juego de la grabación cuando es el
      // mismo que está abierto. Si el CSV es de otro juego (o no hay ninguno abierto), el
      // contexto va marcado como ajeno y el backend guarda la configuración como
      // desconocida, en lugar de apuntarle el perfil de otro juego.
      contextoParaJuego: async ({ appid, gameName }: { appid: number; gameName: string }) => {
        const abierto = contextoDelJuegoAbierto;
        if (!abierto || !hayJuegoAbierto) return null;
        const mismaAppid = appid !== 0 && abierto.appid !== 0 && appid === abierto.appid;
        // El CSV puede venir sin AppID: el nombre es entonces la única identidad.
        const mismoNombre =
          !!gameName && !!abierto.gameName && MismoJuego(gameName, abierto.gameName);
        const corresponde = mismaAppid || (appid === 0 && mismoNombre);

        return {
          appidReal: corresponde ? abierto.appid || null : appid !== 0 ? appid : null,
          comandoConfirmado: abierto.comando,
          revisionMotor: revisionMotor ?? null,
          opcionesSteam: null,
          perfilId: corresponde ? abierto.perfilId : null,
          perfilNombre: corresponde ? abierto.perfilNombre : null,
          cambiosSinGuardar: cambiosSinGuardar ?? false,
          modoProton: corresponde ? abierto.modoProton : null,
          correspondeAlJuego: corresponde,
        };
      },
      onNotify,
    }),
    [
      currentAppid,
      currentGameName,
      currentLaunchCommand,
      hayJuegoAbierto,
      revisionMotor,
      cambiosSinGuardar,
      contextoDelJuegoAbierto,
      onNotify,
    ]
  );
}

/**
 * Instancia única de `useBenchmarks` con las dependencias de guardado ya resueltas.
 *
 * Es el camino que usan tanto la vista de pruebas como la recogida automática, para que
 * analizar a mano y recoger sola pasen por **el mismo** flujo de guardado.
 */
export function useBenchmarksConContexto(opciones: OpcionesCompartidas) {
  const deps = useDependenciasDeGuardado(opciones);
  // `deps` es estable por `useMemo`: pasarlo campo a campo evita recrear los callbacks.
  return useBenchmarks(deps);
}
