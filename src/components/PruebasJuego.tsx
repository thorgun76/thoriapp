import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { RefObject } from 'react';
import { AlertTriangle, ArrowLeft, ArrowRight, Check, Info, Save } from 'lucide-react';
import type { Benchmark } from '../lib/types';
import { useBenchmarks } from '../hooks/useBenchmarks';
import { useConfirm, useToast } from '../hooks/useConfirm';
import { ConfirmDialog } from './ConfirmDialog';
import { GroupComparisonCard } from './GroupComparisonCard';
import { SelectorDeGrupos } from './SelectorDeGrupos';
import { useComparacionUnificada } from '../hooks/useComparacionUnificada';
import { puedeGuardar, useComparison } from '../hooks/useComparison';
import { ComparisonResultCard } from './ComparisonResultCard';
import { RankingCard } from './RankingCard';
import { DetalleGrabacion } from './DetalleGrabacion';
import { api } from '../lib/api';
import type { IdentidadParaFicha } from '../lib/types';
import type { SavedComparison } from '../hooks/useSavedComparisons';
import { useSavedComparisons } from '../hooks/useSavedComparisons';
import { useDetalleDeParticipante } from '../hooks/useDetalleDeParticipante';
import { ListaDeComparaciones } from './ListaDeComparaciones';
import { SavedComparisonDetail } from './SavedComparisonDetail';
import { etiquetaPrueba } from '../lib/pruebaLabel';
import { mensajeBorradoPorJuego } from '../lib/borradoPorJuego';
import { desplazar, desplazamientoDe } from '../lib/desplazamiento';
import { ordenarPorFechaDesc } from '../lib/format';

/**
 * «Pruebas de este juego»: el historial de un juego concreto, en una ventana.
 *
 * Es la versión ligera de la pestaña Benchmarks: **solo lee y borra**. Aquí no se analiza
 * ni se captura nada — para eso está la pestaña Benchmarks, y el botón de abajo lleva
 * allí. Meter el formulario de análisis en la ficha del juego la llenaría de campos que
 * no tienen que ver con optimizar.
 *
 * Todo lo que se enseña sale del backend filtrado por `appid` (`load_benchmarks_for_game`),
 * así que nunca se mezclan juegos. Comparar 1 % lows de juegos distintos no significaría
 * nada: son valores absolutos.
 */

interface Props {
  appid: number;
  gameName: string;
  /**
   * [F18] Clave de identidad del juego **calculada por Rust** (`steam:<appid>`, `heroic:…`).
   *
   * El AppID solo no basta: un juego de Heroic o Lutris no está en Steam y aun así puede
   * tener comparaciones guardadas. `null` cuando el juego no tiene identidad acreditada.
   */
  claveDeJuego?: string | null;
  onClose: () => void;
  /**
   * Lleva a la pestaña Benchmarks con este juego abierto, que es donde se analiza y se
   * guarda una prueba nueva. No se duplica ese formulario aquí.
   */
  onMedir: () => void;
  /**
   * [D3-F1] Informa a `App` de que hay (o deja de haber) un guardado en vuelo.
   *
   * Hasta 6.5.D.3 este componente era un modal y bloqueaba físicamente el menú lateral y el
   * buscador. Integrado en el área principal, esas salidas quedan accesibles y podrían
   * desmontar la vista a mitad de una escritura. `App` no decide **cuándo** se bloquea: se
   * lo dice esta vista, que es quien tiene el cerrojo síncrono.
   *
   * Se invoca en el mismo tick en que el cerrojo se toma y cuando se libera, para que la
   * protección no dependa de un render posterior. Es opcional: sin él, la vista sigue
   * protegiendo sus propias salidas internas.
   */
  onBloqueoDeNavegacion?: (bloqueado: boolean) => void;

  /**
   * [D3-A2] El contenedor que **de verdad** desplaza la página: el `flex-1 overflow-y-auto`
   * de `App`. Integrada en el área principal, esta vista no tiene scroll propio, así que la
   * posición hay que capturarla y devolverla sobre ese nodo y no sobre el cuerpo de la vista.
   *
   * Se pasa como referencia y no se busca subiendo por los ancestros: la búsqueda elegía un
   * nodo u otro según lo larga que fuera la lista de grabaciones, y la restauración podía
   * aplicarse a un elemento distinto del que se midió.
   *
   * Es opcional: montada sola (pruebas del componente), la vista se queda con su cuerpo.
   */
  contenedorDesplazamiento?: RefObject<HTMLElement | null>;
}

export function PruebasJuego({
  appid,
  gameName,
  claveDeJuego = null,
  onClose,
  onMedir,
  onBloqueoDeNavegacion,
  contenedorDesplazamiento,
}: Props) {
  const { toast, setToast } = useToast();
  const { confirmState, ask, close } = useConfirm();
  const notify = useCallback((m: string) => setToast(m), [setToast]);

  const { benchmarks, remove, removeAllForGame, error } = useBenchmarks({
    currentAppid: appid,
    currentGameName: gameName,
    onNotify: notify,
  });


  /**
   * Identidad efectiva de cada grabación, **resuelta por Rust**.
   *
   * El frontend no decide pertenencia: solo enseña lo que llega. Si la llamada falla, el
   * mapa queda vacío y **ninguna** grabación resulta comparable: no se asume que lo sean.
   * Es preferible no ofrecer comparación a ofrecerla sin saber si está autorizada.
   */
  const [identidades, setIdentidades] = useState<Record<string, IdentidadParaFicha>>({});
  /**
   * [C.1.D.2 · R4] Estado de la consulta de identidad: `pendiente`, `resuelta` o `fallida`.
   *
   * Antes empezar y fallar dejaban el mismo mapa vacío, así que «no hay ficha» significaba
   * indefinidamente «recarga pendiente» y una consulta fallida se presentaba como una en
   * curso. Una consulta **fallida** no acredita nada, pero tampoco destruye por sí sola una
   * selección anterior: solo impide iniciar o guardar.
   */
  const [consultaIdentidad, setConsultaIdentidad] = useState<
    'pendiente' | 'resuelta' | 'fallida'
  >('pendiente');
  /**
   * [C.1.D.3 · F4] La identidad **atada a la colección para la que se pidió**.
   *
   * `identidades` y `benchmarks` son dos `useState` distintos: al recargarse el historial,
   * React aplica la colección nueva antes de que corra el efecto que vacía el mapa. Leer
   * `identidades[b.id]` desde el render no acredita de qué colección salió esa ficha, y
   * vaciar el mapa en un efecto no arregla ese hueco: llega **después**.
   *
   * Se guarda junto al mapa la colección exacta enviada a Rust. La ficha solo acepta una
   * identidad si coincide con la colección vigente (mismo juego y mismas grabaciones); si no,
   * la identidad no consta y se presenta como pendiente. No se decide pertenencia aquí: la
   * sigue decidiendo Rust.
   */
  const identidadPedida = useRef<{
    appid: number;
    ids: string;
    identidades: Record<string, IdentidadParaFicha>;
    consulta: 'pendiente' | 'resuelta' | 'fallida';
  }>({ appid: appid, ids: '', identidades: {}, consulta: 'pendiente' });

  useEffect(() => {
    let vigente = true;
    // Se vacía **antes** de pedir las nuevas. Marcar `vigente = false` solo descarta la
    // respuesta que llegue tarde; no impedía que, entre el cambio de historial y su
    // respuesta, el mapa **anterior** siguiera autorizando comparaciones del juego nuevo.
    // Sin mapa no hay nada comparable: es la opción segura.
    setIdentidades({});
    identidadPedida.current = { appid, ids: '', identidades: {}, consulta: 'pendiente' };
    if (benchmarks.length === 0) {
      setConsultaIdentidad('resuelta');
      identidadPedida.current = { appid, ids: '', identidades: {}, consulta: 'resuelta' };
      return;
    }
    setConsultaIdentidad('pendiente');
    const ids = benchmarks.map((b) => b.id).join('\u0000');
    api
      .identidadesDelHistorial(benchmarks)
      .then((r) => {
        if (!vigente) return;
        const mapa = r ?? {};
        setIdentidades(mapa);
        setConsultaIdentidad('resuelta');
        identidadPedida.current = { appid, ids, identidades: mapa, consulta: 'resuelta' };
      })
      .catch(() => {
        if (!vigente) return;
        setIdentidades({});
        setConsultaIdentidad('fallida');
        identidadPedida.current = { appid, ids, identidades: {}, consulta: 'fallida' };
      });
    return () => {
      vigente = false;
    };
  }, [benchmarks, appid]);

  /** Las que no se pueden comparar todavía, con su explicación ya compuesta en Rust. */
  const pendientes = benchmarks
    .map((b) => ({ b, id: identidades[b.id] }))
    .filter((x): x is { b: (typeof benchmarks)[number]; id: IdentidadParaFicha } =>
      Boolean(x.id) && !x.id!.comparable,
    );

  // El coordinador **único**, el mismo que usa Benchmarks (C.1.D.2): la orquestación por
  // cardinalidad no se reimplementa en esta superficie. Desde 6.5.D.2 una pareja 1+1 sí se
  // puede guardar, pero la evaluación sigue siendo de este coordinador y la persistencia la
  // aporta `useComparison` en variante de confirmación externa: aquí no se duplica ninguna
  // regla de guardado.
  const [guardadoEnVuelo, setGuardadoEnVuelo] = useState(false);
  const guardadoEnVueloRef = useRef(false);

  const comparacionUnificada = useComparacionUnificada({
    benchmarks,
    identidades,
    consulta: consultaIdentidad,
    // [6.5.D.2] Con un guardado en vuelo no se inicia ninguna evaluación nueva: cambiar de
    // composición mientras se escribe dejaría la ventana pidiendo algo que ya no presenta.
    guardadoEnVuelo,
  });

  /**
   * Guardado de la pareja desde esta ventana (6.5.D.2).
   *
   * [D.2.1] La comparación 1+1 se evalúa aquí con la **misma autoridad** que en Benchmarks
   * (`useSeleccionDeGrupos` llama a `compare_benchmarks_evaluada`), así que la ventana ya
   * tenía el dato exacto que el guardado necesita: no se evalúa nada nuevo ni se pide nada
   * a Rust para abrir el gesto.
   *
   * El hook se monta en su variante de **confirmación externa**, igual que
   * `BenchmarksView`: no evalúa, solo guarda. Con eso se hereda íntegro el ciclo de
   * `useComparison` —cerrojo síncrono, prevención de duplicados, dudas por par,
   * reconciliación tras una respuesta perdida— sin duplicar una sola regla de persistencia.
   */
  const confirmacionIndividual =
    comparacionUnificada.seleccion.estado.tipo === 'individual'
      ? comparacionUnificada.seleccion.estado.confirmacion
      : null;

  /**
   * ¿Lo que se va a guardar es exactamente lo que se está presentando?
   *
   * Las tres condiciones juntas: la composición sigue siendo de pareja, el resultado es el
   * vigente del coordinador y existe confirmación evaluada. Un resultado de grupos o uno ya
   * descartado no ofrecen guardado —no hay nada que guardar—, y no se amplía la clase de
   * comparaciones que se pueden persistir.
   */
  /**
   * [D.2.2-r2 · F26] Además de todo lo anterior, la selección tiene que estar
   * **acreditada ahora**.
   *
   * `hayResultadoVigente` compara la composición con la que se evaluó: dice que el
   * resultado corresponde a esta pareja, no que su identidad siga acreditada. Durante una
   * recarga de identidad el mapa se vacía antes de pedir, así que el resultado sigue a la
   * vista —lo válido no se destruye— pero no consta que pueda persistirse.
   *
   * Se usa `seleccion.puedeComparar`, que es la acreditación de la selección, y **no**
   * `comparacionUnificada.puedeComparar`, que además incorpora el bloqueo del guardado en
   * vuelo: con esa condición la confirmación se anularía justo mientras se escribe y el
   * propio guardado se invalidaría a sí mismo.
   */
  const acreditadaAhora = comparacionUnificada.seleccion.puedeComparar;

  const confirmacionVigenteParaElPar =
    comparacionUnificada.operacion === 'individual' &&
    comparacionUnificada.seleccion.hayResultadoVigente &&
    acreditadaAhora &&
    confirmacionIndividual != null;

  const {
    confirmacion: confirmacionDelGuardado,
    isSaved: isParejaGuardada,
    saving: guardandoComparacion,
    save: saveCurrentComparison,
    guardadoPerdido: guardadoPerdidoComparacion,
  } = useComparison(
    comparacionUnificada.parIndividual?.antesId,
    comparacionUnificada.parIndividual?.despuesId,
    notify,
    null,
    {
      confirmacion: confirmacionVigenteParaElPar ? confirmacionIndividual : null,
      vigente: confirmacionVigenteParaElPar,
    }
  );

  /**
   * Cerrojo del gesto, además del de `useComparison`.
   *
   * [C.1.D.2 · U1/U3] Es el mismo patrón que `BenchmarksView`: se escribe **en el mismo
   * tick del clic**, así que dos pulsaciones no abren dos operaciones ni un «Comparar»
   * inmediato encuentra la puerta abierta. Además se entrega a `useComparacionUnificada`
   * como `guardadoEnVuelo`, que impide iniciar una evaluación nueva mientras se guarda.
   */

  /**
   * Copia el comando de una grabación para poder volver a ponerlo en Steam.
   *
   * Se confirma con un toast porque el portapapeles no da señal visible: sin aviso el
   * usuario no sabe si se copió.
   */
  const copiarComando = useCallback(async (texto: string) => {
    try {
      await navigator.clipboard.writeText(texto);
      setToast('✓ Comando copiado');
    } catch {
      setToast('❌ No se pudo copiar');
    }
  }, [setToast]);

  /**
   * Detalle individual abierto (C.1.D.3).
   *
   * **Copia de lectura**: se guarda el `Benchmark` y la identidad que había al abrirlo, no el
   * `id`. Esta ventana tiene su propio `useBenchmarks`, que se recarga cuando cambia el
   * historial (recogida global, retención): buscar luego el `id` en la lista viva haría que
   * la ficha desapareciera o cambiara sola mientras se lee.
   *
   * No es un modal apilado: sustituye el **contenido** del cuerpo de esta misma ventana, con
   * un botón «Volver». `useComparacionUnificada` sigue montado.
   */
  const [detalle, setDetalle] = useState<{
    bench: Benchmark;
    identidad: IdentidadParaFicha | null;
    estadoIdentidad: 'pendiente' | 'resuelta' | 'fallida';
  } | null>(null);

  /**
   * [C.1.D.3 · F2] Desplazamiento y foco del acceso de origen.
   *
   * El cuerpo es el fallback del montaje aislado; en App el propietario efectivo es el
   * contenedor recibido por referencia (D3-A2). No se busca subiendo por los ancestros:
   * capturar y restaurar deben actuar siempre sobre el mismo nodo.
   */
  const cuerpoRef = useRef<HTMLDivElement | null>(null);
  const desplazamientoPrevio = useRef<number | null>(null);

  /**
   * [D3-A2] Propietario del desplazamiento vertical.
   *
   * Mientras esto fue un modal, el panel tenía una altura fija (`h-[85dvh]`) y el cuerpo
   * era su propio contenedor con scroll. Integrada en el área principal, ningún ancestro
   * impone altura: el cuerpo crece con su contenido y `overflow-y-auto` nunca se activa.
   * Quien desplaza de verdad es el contenedor de `App.tsx` (`flex-1 overflow-y-auto`).
   *
   * Ese contenedor **se conoce**: `App` lo tiene en `contenidoRef` y lo pasa por
   * `contenedorDesplazamiento`. Se prioriza esa referencia.
   *
   * Antes se buscaba subiendo por los ancestros y quedándose con el primero que desbordara.
   * Eso identificaba elementos **distintos según el contenido**: con un historial largo
   * desbordaba un nodo y con uno corto otro, así que la posición capturada al abrir un
   * detalle se restauraba sobre un elemento que no era el mismo. Con la referencia
   * explícita, captura y restauración caen siempre en el mismo contenedor, desborde o no
   * (restaurar no necesita que desborde; solo capturar tiene sentido si desborda).
   *
   * El fallback al cuerpo se conserva para el montaje aislado del componente —las pruebas
   * lo montan sin `App`— y porque `cuerpoRef` siempre es un contenedor válido. No se
   * introducen alturas artificiales ni barras anidadas.
   */
  const contenedorDesplazable = useCallback((): HTMLElement | null => {
    if (contenedorDesplazamiento?.current) return contenedorDesplazamiento.current;
    return cuerpoRef.current;
  }, [contenedorDesplazamiento]);
  const testidDeOrigen = useRef<string | null>(null);

  const abrirDetalleInterno = useCallback(
    (b: Benchmark) => {
      // [C.1.D.3 · F4] Solo se acepta una identidad que proceda de **esta** colección.
      const pedida = identidadPedida.current;
      const idsVigentes = benchmarks.map((x) => x.id).join('\u0000');
      const corresponde = pedida.appid === appid && pedida.ids === idsVigentes;
      setDetalle({
        bench: b,
        identidad: corresponde ? pedida.identidades[b.id] ?? null : null,
        estadoIdentidad: corresponde ? pedida.consulta : 'pendiente',
      });
    },
    [benchmarks, appid]
  );

  /**
   * Abre la ficha recordando **antes de cambiar el estado** desde dónde se abrió.
   *
   * [C.1.D.3 · F2] El cuerpo de esta ventana es su propio contenedor de scroll. Se mide
   * sincrónicamente en el manejador, con el DOM aún en su estado previo: en un efecto
   * posterior el contenido ya se sustituyó y el navegador puede haber recortado la posición.
   */
  const abrirDetalle = useCallback(
    (b: Benchmark) => {
      testidDeOrigen.current = `abrir-detalle-${b.id}`;
      // [D3-A2] Se mide el propietario efectivo, no el cuerpo por suposición.
      desplazamientoPrevio.current = desplazamientoDe(contenedorDesplazable());
      abrirDetalleInterno(b);
    },
    [abrirDetalleInterno]
  );


  /**
   * [C.1.D.3 · F2] Al presentar la ficha se sube al principio del cuerpo; al volver se
   * restaura la posición capturada y se devuelve el foco.
   *
   * La captura **no** se hace aquí: se hace en `abrirDetalle`, antes de cambiar el estado,
   * porque en este efecto el contenido anterior ya está desmontado y el navegador pudo
   * recortar el desplazamiento al encogerse el cuerpo.
   */
  useEffect(() => {
    // [D3-A2] El mismo propietario que se midió al abrir: puede no ser `cuerpoRef`.
    const cuerpo = contenedorDesplazable();
    if (detalle) {
      desplazar(cuerpo, 0);
      return;
    }
    // Al volver, el cuerpo con la lista se monta en este mismo commit: se restaura después.
    const previo = desplazamientoPrevio.current;
    if (previo === null) return;
    desplazamientoPrevio.current = null;
    desplazar(cuerpo, previo);
    // El foco va al final y sin arrastrar el contenedor: `preventScroll` evita que enfocar
    // anule la posición recién restaurada.
    const testid = testidDeOrigen.current;
    testidDeOrigen.current = null;
    const origen = testid
      ? document.querySelector<HTMLElement>(`[data-testid="${testid}"]`)
      : null;
    // Alternativa coherente si la fila ya no está: la primera grabación del historial, que
    // es el mismo sitio donde se estaba; si tampoco hay, el propio cuerpo.
    const destino =
      origen ?? document.querySelector<HTMLElement>('[data-testid^="abrir-detalle-"]');
    if (destino) destino.focus({ preventScroll: true });
    else cuerpo?.focus({ preventScroll: true });
  }, [detalle]);

  /**
   * [C.1.D.3 · F4] Un cambio de juego no puede seguir enseñando la grabación del anterior.
   * El componente se monta por juego desde `App.tsx`, pero se deja explícito para que un
   * cambio de `appid` sin desmontar no arrastre la ficha.
   */
  useEffect(() => {
    setDetalle(null);
  }, [appid]);

  const confirmarBorrado = (b: Benchmark) =>
    ask({
      title: `¿Borrar ${etiquetaPrueba(b)}?`,
      message:
        'Se elimina esta grabación del historial de este juego. Las demás no cambian y los números no se renumeran.',
      confirmLabel: 'Borrar',
      onConfirm: () => remove(b.id),
    });

  /**
   * Confirmación del borrado masivo **de este juego**.
   *
   * Antes decía «Se eliminarán las ${benchmarks.length} grabaciones», es decir, contaba
   * también las de identidad pendiente, que el motor **conserva** (`juego_borrable_en_bloque`
   * exige pertenencia acreditada). En la validación real el diálogo anunció 3 y el motor borró
   * 2. El texto se compone en `mensajeBorradoPorJuego`, que no inventa cantidades y nombra la
   * grabación conservada cuando Rust la marca como pendiente.
   */
  const confirmarBorradoTotal = () =>
    ask({
      title: '¿Borrar las grabaciones de este juego?',
      message: mensajeBorradoPorJuego(gameName, benchmarks, identidades),
      confirmLabel: 'Borrar todas',
      onConfirm: () => removeAllForGame(),
    });

  /* ═══════════════════ Comparaciones guardadas de este juego ═══════════════════ */

  /**
   * Pestaña activa. `historial` primero: es el uso normal de esta ventana, y las
   * comparaciones guardadas son una consulta puntual.
   */
  const [pestana, setPestana] = useState<'historial' | 'comparaciones'>('historial');
  const pestanaComparacionesRef = useRef<HTMLButtonElement>(null);

  const guardadas = useSavedComparisons(notify);

  /**
   * Entrada del inventario que corresponde a **este** juego, resuelta por Rust.
   *
   * La pertenencia **no** se decide aquí. `appid` no basta: un perfil de Heroic o Lutris
   * tiene identidad estructurada y puede no tener AppID de Steam. Rust ya agrupa con las
   * claves que conoce y entrega `idsDeComparaciones`, así que basta con localizar la
   * entrada. Se prueban las dos vías que el inventario ofrece —el AppID acreditado y las
   * claves estructuradas— y, si ninguna identifica el juego sin ambigüedad, no se asocia
   * nada: se dice que no se pudo, en vez de enseñar una lista vacía que afirmaría «no hay».
   */
  const [inventario, setInventario] = useState<{
    estado: 'cargando' | 'listo' | 'error';
    /**
     * [F18-r2] Estado explícito de incertidumbre, en vez de un booleano.
     *
     * `sin_datos` y `identidad_sin_resolver` son cosas distintas y no se pueden confundir:
     *
     *   - `resuelta`: se localizó la entrada del juego. Sus `idsDeComparaciones` son suyos.
     *   - `sin_datos`: el juego está identificado por Rust y **no tiene** entrada porque no
     *     conserva ninguna comparación. Es una ausencia real, no un fallo.
     *   - `identidad_sin_resolver`: no se puede afirmar qué comparaciones le corresponden
     *     (ambigüedad, o un juego sin identidad acreditada). No se afirma que existan.
     *   - `error`: la consulta falló. Nunca equivale a «no hay».
     */
    situacion: 'resuelta' | 'historica' | 'sin_datos' | 'identidad_sin_resolver' | 'error';
    mensaje: string;
    /** [F19] Solo en `historica`: las comparaciones presentables y su AppID observado. */
    historica?: { appid: number | null; ids: string[] };
    /** [F18-r5] Ids que devolvió Rust, sin envolverlos en un objeto inventado. */
    pruebaIds?: string[];
    comparacionIds?: string[];
    comparaciones?: number;
    /** Clave del grupo resuelto, solo informativa (no se usa para decidir nada). */
    claveResuelta?: string;
    porNombre?: boolean;
  }>({ estado: 'cargando', situacion: 'resuelta', mensaje: '' });

  const cargarInventario = useCallback(async () => {
    try {
      /*
       * [F18-r4] La pertenencia se resuelve en **Rust**, no aquí.
       *
       * Antes el frontend comparaba claves (`steam:<appid>`, `appid:<n>`) contra las del
       * inventario. Eso era un segundo motor de identidad y fallaba justo en el caso
       * nominal: un juego con AppID conocido cuyos datos están agrupados por nombre
       * (`name:palworld`) no casaba por ninguna vía y se anunciaba «sin datos» teniendo
       * cuatro comparaciones.
       *
       * Ahora se pide la resolución con el contexto real del juego abierto y se obedece el
       * resultado, incluido su motivo. Esta llamada sirve solo para **presentar**: no
       * autoriza a comparar ni a borrar, y el frontend no la usa para eso.
       */
      const r = await api.presentacionDeJuego({
        appid,
        nombre: gameName,
        clave: claveDeJuego,
      });

      /*
       * [F18-r5] Se consume el contrato **directamente**: el estado guarda los ids y los
       * contadores de la resolución, sin fabricar un `JuegoConDatos` falso.
       *
       * Fabricarlo obligaba a inventar `asignacionSegura: true` e `instalacion:
       * 'sin_evidencia'`, dos afirmaciones que Rust nunca hizo. Esas invenciones son
       * justamente lo que la auditoría señaló.
       */
      if ('resuelta' in r) {
        const j = r.resuelta;
        setInventario({
          estado: 'listo',
          situacion: j.comparaciones > 0 ? 'resuelta' : 'sin_datos',
          mensaje: '',
          pruebaIds: j.ids_de_pruebas,
          comparacionIds: j.ids_de_comparaciones,
          comparaciones: j.comparaciones,
          claveResuelta: j.clave,
          porNombre: j.por_nombre,
        });
        return;
      }

      // [F19] Sin grupo propio, pero con comparaciones presentables como históricas.
      if ('historica' in r) {
        const h = r.historica;
        setInventario({
          estado: 'listo',
          situacion: 'historica',
          mensaje:
            'Estas comparaciones se guardaron cuando el juego todavía no tenía identidad acreditada. Se pueden consultar, pero no cuentan como nuevas evaluaciones.',
          comparacionIds: h.ids_de_comparaciones,
          comparaciones: h.ids_de_comparaciones.length,
          historica: { appid: h.appid, ids: h.ids_de_comparaciones },
        });
        return;
      }

      // Sin resolución: se presenta el motivo, no una lista vacía que afirmaría «no hay».
      const { motivo } = r.sin_resolucion;
      if (motivo === 'sin_datos') {
        setInventario({ estado: 'listo', situacion: 'sin_datos', mensaje: '' });
        return;
      }
      if (motivo === 'ambigua') {
        setInventario({
          estado: 'listo',
          situacion: 'identidad_sin_resolver',
          mensaje:
            'No se puede determinar con certeza qué comparaciones guardadas son de este juego: hay más de una identidad que podría corresponderle.',
        });
        return;
      }
      if (motivo === 'contradictoria') {
        setInventario({
          estado: 'listo',
          situacion: 'identidad_sin_resolver',
          mensaje:
            'Los datos conservados de este juego se contradicen entre sí, así que no se le asignan comparaciones. Puedes consultar las que no tengan ficha desde Mi biblioteca → Ver juegos no detectados → Comparaciones sin ficha.',
        });
        return;
      }
      // `identidad_sin_resolver`
      setInventario({
        estado: 'listo',
        situacion: 'identidad_sin_resolver',
        mensaje:
          'Este juego no tiene una identidad vinculada, así que no se puede determinar qué comparaciones guardadas son suyas.',
      });
    } catch (e) {
      // Un fallo de lectura **no** es «no hay comparaciones».
      setInventario({
        estado: 'error',
        situacion: 'error',
        mensaje: String(e),
      });
    }
  }, [appid, claveDeJuego, gameName]);

  // Se consulta al abrir y cuando cambia la colección guardada (se borró o se añadió algo),
  // para que los contadores no se queden viejos. `guardadas.items` es la señal: el hook ya
  // recarga por su cuenta al recibir el aviso entre pantallas.
  useEffect(() => {
    void cargarInventario();
  }, [cargarInventario, guardadas.items]);

  /**
   * Comparaciones de este juego: cruce de los ids que resolvió Rust con los registros
   * guardados. Se cruzan **ids**, no nombres: `SavedComparison` solo trae `game_name`, y
   * agrupar por él reintroduciría la regla de identidad que Rust ya aplicó.
   *
   * Se ordenan de la más reciente a la más antigua, con el mismo criterio que la lista
   * global (fecha de guardado).
   */
  const comparacionesDelJuego = useMemo(() => {
    const idsResueltos = inventario.comparacionIds;
    if (!idsResueltos || idsResueltos.length === 0) return [];
    const ids = new Set(idsResueltos);
    return ordenarPorFechaDesc(
      guardadas.items.filter((c) => ids.has(c.id)),
      (c: SavedComparison) => c.saved_at
    );
  }, [inventario.comparacionIds, guardadas.items]);

  /**
   * Contador de la pestaña. `null` = no se muestra.
   *
   * Se calcula sobre las filas que de verdad se van a pintar, no sobre el contador de Rust
   * (`inventario.juego.comparaciones`), porque si alguna comparación se borró y el
   * inventario aún no se ha recargado, ese número sería el viejo. Y solo existe cuando hay
   * una asociación segura: si no se pudo resolver la identidad, no hay cifra que dar.
   */
  const contadorDeComparaciones =
    inventario.estado === 'listo' &&
    (inventario.situacion === 'resuelta' || inventario.situacion === 'historica')
      ? comparacionesDelJuego.length
      : null;

  /** Detalle de una comparación guardada (no del historial). */
  const [comparacionAbierta, setComparacionAbierta] = useState<string | null>(null);
  const seleccionada =
    guardadas.items.find((c) => c.id === comparacionAbierta) ?? null;

  /**
   * Detalle de participante dentro de una comparación guardada. Usa el hook compartido con
   * el `scroller` de **esta** ventana: su cuerpo es suyo y no el de `App.tsx`.
   */
  const detalleGuardada = useDetalleDeParticipante({
    // [D3-A2] Mismo propietario efectivo que el resto de la vista; ver `contenedorDesplazable`.
    scroller: contenedorDesplazable,
    origenDelFoco: () =>
      document.querySelector<HTMLElement>('[data-testid^="abrir-detalle-participante-"]') ??
      pestanaComparacionesRef.current,
    bloqueadoPorConfirmacion: !!confirmState,
    // El orden de Escape lo decide el listener único de esta ventana (hay cuatro niveles).
    gestionaEscape: false,
  });

  // [6.5.F.2.C.6] La cabecera es la única zona de navegación de la subvista. En App
  // todas sus vistas comparten el scroller externo; el montaje aislado conserva su cuerpo.
  const navegacionIntegrada = !!contenedorDesplazamiento;

  // Se deriva del panel VISIBLE: cambiar de pestaña no descarta el detalle de la otra.
  // No hay un segundo estado de navegación ni un segundo propietario del retorno.
  let nivelDeRetorno: 'participante' | 'comparacion' | 'grabacion' | null = null;
  if (pestana === 'comparaciones') {
    if (detalleGuardada.abierto) nivelDeRetorno = 'participante';
    else if (seleccionada) nivelDeRetorno = 'comparacion';
  } else if (detalle) {
    nivelDeRetorno = 'grabacion';
  }
  let etiquetaDeRetorno = 'Volver al listado';
  if (nivelDeRetorno === 'grabacion') etiquetaDeRetorno = 'Volver al historial';
  else if (nivelDeRetorno === 'participante' && seleccionada) etiquetaDeRetorno = 'Volver a la comparación';

  /**
   * Durante un guardado pendiente no se navega.
   *
   * Si la ventana se desmonta a mitad, la escritura puede ocurrir sin que el usuario llegue
   * a saberlo: cerrar, salir por Escape o clicar fuera dejarían una comparación guardada que
   * la pantalla ya no puede confirmar. Es una protección **temporal**, del gesto, no un
   * cambio de la navegación global: al terminar se restablece sola.
   *
   * No confunde una operación en curso con una duda ya resuelta: `guardadoEnVuelo` es solo
   * el tiempo que dura la llamada; la incertidumbre persistente vive en `guardadoPerdido` y
   * no bloquea la navegación.
   */
  const navegacionBloqueada = guardadoEnVuelo;

  /**
   * [F28] Las demás salidas y las mutaciones de contexto, protegidas igual que «Cerrar».
   *
   * Bloquear solo el botón de cerrar dejaba tres caminos abiertos para perder el contexto
   * de una escritura en curso: «Medir una prueba nueva» desmonta la ventana, cambiar de
   * pestaña la saca de la vista y cambiar los participantes invalida el resultado que se
   * está guardando. Se protege el **manejador**, no la apariencia: un botón deshabilitado
   * es una pista, no un contrato.
   */
  const avisarBloqueado = useCallback(() => {
    notify('Espera a que termine el guardado.');
  }, [notify]);

  const medirSiSePuede = useCallback(() => {
    if (guardadoEnVueloRef.current) {
      avisarBloqueado();
      return;
    }
    onMedir();
  }, [avisarBloqueado, onMedir]);

  /**
   * [F28] La selección que ve el selector, con sus mutaciones pasando por el cerrojo.
   *
   * Se envuelven las cuatro acciones que alteran la composición —marcar, quitar, limpiar y
   * comparar— en vez de bloquear la apariencia de cada botón: cambiar los participantes
   * durante la escritura invalidaría la confirmación que se está guardando. No se modifica
   * `SelectorDeGrupos`: recibe un objeto con la misma forma.
   */
  const seleccionProtegida = useMemo(() => {
    const permitir = (accion: () => void) => () => {
      if (guardadoEnVueloRef.current) {
        avisarBloqueado();
        return;
      }
      accion();
    };
    const permitirConId = (accion: (id: string) => void) => (id: string) => {
      if (guardadoEnVueloRef.current) {
        avisarBloqueado();
        return;
      }
      accion(id);
    };
    return {
      ...comparacionUnificada.seleccion,
      alternar: (
        id: string,
        lado: Parameters<typeof comparacionUnificada.seleccion.alternar>[1]
      ) => {
        if (guardadoEnVueloRef.current) {
          avisarBloqueado();
          return;
        }
        comparacionUnificada.seleccion.alternar(id, lado);
      },
      quitar: permitirConId(comparacionUnificada.seleccion.quitar),
      limpiar: permitir(comparacionUnificada.seleccion.limpiar),
      // `ejecutar` devuelve si la evaluación llegó a pedirse: bloqueado, no se pidió.
      ejecutar: (): boolean => {
        if (guardadoEnVueloRef.current) {
          avisarBloqueado();
          return false;
        }
        return comparacionUnificada.seleccion.ejecutar();
      },
    };
  }, [comparacionUnificada.seleccion, avisarBloqueado]);

  /**
   * [F28] Borrados durante un guardado pendiente.
   *
   * Borrar la grabación que se está persistiendo —o todas— invalidaría la operación a
   * mitad: el origen podría estar escribiendo una comparación de pruebas que ya no existen.
   */
  const borrarGrabacionSiSePuede = useCallback(
    (b: Benchmark) => {
      if (guardadoEnVueloRef.current) {
        avisarBloqueado();
        return;
      }
      confirmarBorrado(b);
    },
    // `confirmarBorrado` se define en el componente y no es estable; se incluye para que el
    // envoltorio cierre sobre la versión vigente.
    [avisarBloqueado, confirmarBorrado]
  );

  const borrarTodoSiSePuede = useCallback(() => {
    if (guardadoEnVueloRef.current) {
      avisarBloqueado();
      return;
    }
    confirmarBorradoTotal();
  }, [avisarBloqueado, confirmarBorradoTotal]);

  const cambiarPestana = useCallback(
    (nueva: 'historial' | 'comparaciones') => {
      if (guardadoEnVueloRef.current) {
        avisarBloqueado();
        return;
      }
      if (nueva === pestana) return;
      // Ahora se puede cambiar de pestaña desde cualquier posición de lectura.
      // No se arrastra el desplazamiento de un panel a otro ni se descartan sus detalles.
      desplazar(contenedorDesplazable(), 0);
      setPestana(nueva);
    },
    [avisarBloqueado, contenedorDesplazable, pestana]
  );
  const cerrarSiSePuede = useCallback(() => {
    if (guardadoEnVueloRef.current) {
      notify('Espera a que termine el guardado para cerrar.');
      return;
    }
    onClose();
  }, [notify, onClose]);

  // El control de cabecera y Escape recorren los mismos niveles visibles. Los retornos
  // de grabaciones conservan sus efectos originales de restauración de scroll y foco.
  const volverContextual = useCallback(() => {
    if (guardadoEnVueloRef.current) {
      avisarBloqueado();
      return;
    }
    if (nivelDeRetorno === 'participante') {
      detalleGuardada.cerrar();
    } else if (nivelDeRetorno === 'grabacion') {
      setDetalle(null);
    } else if (nivelDeRetorno === 'comparacion') {
      // El botón contextual desaparece al mostrar el listado. La pestaña estable queda
      // como destino de foco, y el listado se presenta desde su comienzo.
      setComparacionAbierta(null);
      desplazar(contenedorDesplazable(), 0);
      pestanaComparacionesRef.current?.focus({ preventScroll: true });
    }
  }, [nivelDeRetorno, detalleGuardada.cerrar, avisarBloqueado, contenedorDesplazable]);

  /**
   * Escape mantiene un único listener: primero la confirmación, luego el detalle del
   * panel visible, finalmente la salida a la ficha con su guarda de guardado pendiente.
   * Un detalle conservado en la otra pestaña nunca intercepta este gesto.
   */
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || confirmState) return;
      if (nivelDeRetorno) {
        volverContextual();
        return;
      }
      cerrarSiSePuede();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [cerrarSiSePuede, confirmState, nivelDeRetorno, volverContextual]);

  /**
   * ¿Se puede ofrecer el guardado de la pareja presentada?
   *
   * Reutiliza `puedeGuardar` de `useComparison`, que es la regla única: hay confirmación, no
   * está guardada ya, no hay guardado en curso y no hay duda pendiente sobre este par.
   */
  const sePuedeGuardarPareja =
    confirmacionVigenteParaElPar &&
    confirmacionDelGuardado === confirmacionIndividual &&
    puedeGuardar({
      confirmacion: confirmacionDelGuardado,
      isSaved: isParejaGuardada,
      saving: guardandoComparacion,
      guardadoPerdido: guardadoPerdidoComparacion,
    });

  /**
   * Guardado desde esta ventana.
   *
   * [C.1.D.2 · D4] Las guardas se comprueban **también aquí**, no solo deshabilitando el
   * botón: un botón deshabilitado es una pista visual, no un contrato. No se invoca el IPC
   * directamente: se delega en `save` de `useComparison`, que conserva todas las
   * protecciones (cerrojo, duplicados, dudas por par, reconciliación).
   */
  const guardarDesdeAqui = useCallback(() => {
    if (!sePuedeGuardarPareja) return;
    // [F26] La acreditación se comprueba **también aquí**: si dejó de constar entre el
    // render y el clic, no se inicia el IPC.
    if (!acreditadaAhora) return;
    // Cerrojo síncrono del gesto completo: se toma en el mismo tick del clic.
    if (guardadoEnVueloRef.current) return;
    guardadoEnVueloRef.current = true;
    setGuardadoEnVuelo(true);
    // [D3-F1] El aviso a App va **en el mismo tick**, no en un efecto: la navegación externa
    // consulta un ref y no debe encontrar una ventana en la que aún parezca libre.
    onBloqueoDeNavegacion?.(true);
    // `finally` libera el ref síncrono; el estado de `useComparison` se libera por su lado.
    void saveCurrentComparison().finally(() => {
      guardadoEnVueloRef.current = false;
      setGuardadoEnVuelo(false);
      onBloqueoDeNavegacion?.(false);
    });
  }, [sePuedeGuardarPareja, acreditadaAhora, saveCurrentComparison, onBloqueoDeNavegacion]);

  const askEliminarComparacion = (c: SavedComparison) =>
    ask({
      title: 'Eliminar comparación',
      message: `Se eliminará la prueba de ${c.game_name || 'este juego'}. Esta acción no se puede deshacer.`,
      confirmLabel: 'Eliminar',
      onConfirm: async () => {
        await guardadas.remove(c.id);
        if (comparacionAbierta === c.id) setComparacionAbierta(null);
      },
    });

  const vacio = benchmarks.length === 0;

  return (
    /*
      [6.5.D.3] Esto ya no es un modal: es una subvista del área principal.
      Se han quitado el fondo oscurecido, el velo que cerraba al clic, el centrado, la
      altura fija (`85dvh`) y la anchura `max-w-4xl`. El tamaño y los márgenes los pone
      ahora el contenedor de la vista en `App.tsx`, con las mismas convenciones que la
      ficha del juego. Se conserva `aria-labelledby` para que el título siga nombrando la
      región, pero desaparece `role="dialog"`/`aria-modal`: no hay diálogo que atrapar.
    */
    <section aria-labelledby="titulo-pruebas-juego" className="flex flex-col">
      {/* La cabecera sticky debe quedar en el scroller real, sin los overflow del antiguo modal. */}
      <div className={`relative flex flex-col rounded-2xl bg-[var(--bg)] border border-[var(--border)] ${
        navegacionIntegrada ? 'overflow-visible' : 'overflow-hidden'
      }`}>
        <header
          data-testid="navegacion-pruebas-juego"
          className="sticky top-0 z-10 flex min-w-0 flex-col gap-2 px-3 sm:px-6 py-2 border-b border-[var(--border)] bg-[var(--surface)] shrink-0 rounded-t-2xl"
        >
          <div className="flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-0">
            <p className="text-[11px] font-bold uppercase tracking-[0.14em] text-[var(--text-dim)]">
              Pruebas del juego
            </p>
            <h2 id="titulo-pruebas-juego" title={gameName} className="min-w-0 text-base font-bold text-[var(--text)] truncate">
              {gameName}
            </h2>
          </div>
          <nav aria-label="Navegación de las pruebas del juego" className="flex min-w-0 flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={cerrarSiSePuede}
              disabled={navegacionBloqueada}
              className="inline-flex shrink-0 max-w-full items-center gap-1.5 rounded-lg border border-[var(--border-hover)] bg-[var(--surface)] px-3 py-1.5 text-xs font-semibold text-[var(--text)] transition-colors hover:border-[var(--action)] hover:text-[var(--action)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:border-[var(--border-hover)] disabled:hover:text-[var(--text)]"
              aria-label="Volver a la ficha del juego"
            >
              ← Volver a la ficha
            </button>
            <div
              role="tablist"
              aria-label="Contenido de las pruebas del juego"
              className="flex min-w-0 max-w-full flex-wrap items-center gap-2"
            >
              <button
                type="button"
                role="tab"
                id="pestana-historial"
                aria-selected={pestana === 'historial'}
                aria-controls={pestana === 'historial' ? 'panel-historial' : undefined}
                onClick={() => cambiarPestana('historial')}
                className={`max-w-full rounded-lg border px-3 py-1.5 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] ${
                  pestana === 'historial'
                    ? 'bg-action/10 border-[var(--action)] text-[var(--text)]'
                    : 'bg-[var(--surface)] border-[var(--border-hover)] text-[var(--text-muted)] hover:border-[var(--action)] hover:text-[var(--text)]'
                }`}
              >
                Historial
              </button>
              <button
                type="button"
                role="tab"
                id="pestana-comparaciones"
                ref={pestanaComparacionesRef}
                aria-selected={pestana === 'comparaciones'}
                aria-controls={pestana === 'comparaciones' ? 'panel-comparaciones' : undefined}
                onClick={() => cambiarPestana('comparaciones')}
                className={`max-w-full rounded-lg border px-3 py-1.5 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] ${
                  pestana === 'comparaciones'
                    ? 'bg-action/10 border-[var(--action)] text-[var(--text)]'
                    : 'bg-[var(--surface)] border-[var(--border-hover)] text-[var(--text-muted)] hover:border-[var(--action)] hover:text-[var(--text)]'
                }`}
              >
                Comparaciones guardadas
                {contadorDeComparaciones !== null && (
                  <span className="ml-1.5 text-xs text-[var(--text-dim)] tabular-nums">
                    ({contadorDeComparaciones})
                  </span>
                )}
              </button>
            </div>

            {nivelDeRetorno && (
              <button
                type="button"
                onClick={volverContextual}
                disabled={navegacionBloqueada}
                aria-label={etiquetaDeRetorno === 'Volver al listado' ? 'Volver al listado de comparaciones' : undefined}
                data-testid={nivelDeRetorno === 'comparacion' ? undefined : 'detalle-volver'}
                className="inline-flex max-w-full items-center gap-1.5 rounded-lg border border-[var(--border-hover)] bg-[var(--surface)] px-3 py-1.5 text-xs font-semibold text-[var(--text)] transition-colors hover:border-[var(--action)] hover:text-[var(--action)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] disabled:opacity-50 disabled:cursor-not-allowed"
              >
                <ArrowLeft className="w-4 h-4 shrink-0" aria-hidden="true" />
                {etiquetaDeRetorno}
              </button>
            )}
          </nav>
        </header>

        <div
          ref={cuerpoRef}
          role="tabpanel"
          id={`panel-${pestana}`}
          aria-labelledby={`pestana-${pestana}`}
          className={`flex-1 min-h-0 p-6 space-y-5 ${
            navegacionIntegrada ? 'overflow-visible' : 'overflow-y-auto scroll-pt-14'
          }`}
        >
          {/* [C.1.D.3] Detalle individual. Se pinta **antes** que la lista y los avisos y
              los sustituye: es navegación interna dentro de esta misma ventana, no un modal
              encima. La ventana, el header y su botón de cerrar siguen siendo los mismos, así
              que no hay dos capas que puedan cerrarse a la vez. */}
          {pestana === 'comparaciones' ? (
            <div className="space-y-4">
              {/* Nivel 1 del detalle: la comparación guardada sustituye al listado. */}
              {detalleGuardada.abierto ? (
                <DetalleGrabacion
                  bench={detalleGuardada.abierto.bench}
                  procedencia={detalleGuardada.abierto.procedencia}
                  onCopy={copiarComando}
                />
              ) : seleccionada ? (
                /* Nivel 2: la comparación entera. La evaluación se transporta **tal cual**
                   la guardó Rust: no se reinterpreta al abrirla. */
                <SavedComparisonDetail
                  comparison={seleccionada.comparison}
                  evaluacion={seleccionada.evaluacion}
                  estadoDeLaEvaluacion={seleccionada.estado_de_la_evaluacion}
                  savedAt={seleccionada.saved_at}
                  onDelete={() => askEliminarComparacion(seleccionada)}
                  onCopy={copiarComando}
                  onOpenDetalle={(b) =>
                    detalleGuardada.abrir(b, `abrir-detalle-participante-${b.id}`)
                  }
                />
              ) : inventario.estado === 'cargando' ? (
                <p className="text-sm text-[var(--text-muted)]">
                  Comprobando qué comparaciones guardadas son de este juego…
                </p>
              ) : inventario.estado === 'error' ? (
                /* Un fallo de lectura no es «no hay ninguna». */
                <div role="alert" className="p-4 rounded-xl bg-[var(--caution-bg)] border border-caution/50">
                  <p className="flex items-center gap-2 text-sm font-semibold text-[var(--caution)] mb-1">
                    <AlertTriangle className="w-4 h-4" />
                    No se pudieron leer tus comparaciones guardadas
                  </p>
                  <p className="text-xs text-[var(--text-muted)] break-words">{inventario.mensaje}</p>
                </div>
              ) : inventario.situacion === 'identidad_sin_resolver' ? (
                /* No se puede afirmar qué comparaciones son suyas. Se dice, y no se
                   enseña una lista vacía que afirmaría «no hay». */
                <div className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
                  <p className="flex items-center gap-2 text-sm font-semibold text-[var(--text)] mb-1">
                    <Info className="w-4 h-4 text-[var(--text-muted)]" />
                    No se puede determinar qué comparaciones son de este juego
                  </p>
                  <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                    {inventario.mensaje} Puedes consultarlas todas en «Comparaciones».
                  </p>
                </div>
              ) : inventario.situacion === 'historica' ? (
                /* [F19] Sin grupo propio, pero ambos participantes conservaron la misma
                   identidad observada. Se consultan, con la advertencia a la vista: no son
                   una nueva evaluación ni acreditan identidad. */
                <div className="space-y-3">
                  <div className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
                    <p className="flex items-center gap-2 text-sm font-semibold text-[var(--text)] mb-1">
                      <Info className="w-4 h-4 text-[var(--text-muted)]" />
                      Comparaciones históricas
                    </p>
                    <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                      {inventario.mensaje}
                    </p>
                  </div>
                  <ListaDeComparaciones
                    registros={comparacionesDelJuego}
                    onAbrir={(c) => setComparacionAbierta(c.id)}
                    onEliminar={askEliminarComparacion}
                    mostrarJuego="nunca"
                  />
                </div>
              ) : comparacionesDelJuego.length === 0 ? (
                /* Ausencia real: el juego está identificado y no conserva ninguna
                   comparación (`sin_datos`), o el inventario lo sitúa sin ninguna. */
                <p className="text-sm text-[var(--text-muted)]">
                  Este juego no tiene comparaciones guardadas.
                </p>
              ) : (
                <ListaDeComparaciones
                  registros={comparacionesDelJuego}
                  onAbrir={(c) => setComparacionAbierta(c.id)}
                  onEliminar={askEliminarComparacion}
                  mostrarJuego="nunca"
                />
              )}
            </div>
          ) : detalle ? (
            <DetalleGrabacion
              bench={detalle.bench}
              procedencia="historial"
              identidad={detalle.identidad}
              estadoIdentidad={detalle.estadoIdentidad}
              onCopy={copiarComando}
            />
          ) : (
          <>
          {/* No se pudieron leer: NO es «no hay ninguna». Se dice cuál de las dos cosas
              pasa, porque la pantalla vacía de abajo afirmaría lo segundo. */}
          {error && (
            <div
              role="alert"
              className="p-4 rounded-xl bg-[var(--caution-bg)] border border-caution/50"
            >
              <p className="flex items-center gap-2 text-sm font-semibold text-[var(--caution)] mb-1">
                <AlertTriangle className="w-4 h-4" />
                No se pudo leer el historial de {gameName}
              </p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed break-words">
                {error}
              </p>
            </div>
          )}
          {error ? null : vacio ? (
            <div className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
              <p className="flex items-center gap-2 text-sm font-semibold text-[var(--text)] mb-1">
                <Info className="w-4 h-4 text-[#38bdf8]" />
                Todavía no hay pruebas de {gameName}
              </p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                Graba con <strong>Shift+F2</strong> dentro del juego, cierra la grabación y
                la app la analizará y la guardará sola. Con la segunda ya se puede comparar
                cuál va mejor.
              </p>
            </div>
          ) : (
            <>
              <RankingCard
                rows={benchmarks}
                identidades={identidades}
                onDelete={borrarGrabacionSiSePuede}
                onDeleteAll={borrarTodoSiSePuede}
                onCopy={copiarComando}
                onOpenDetalle={abrirDetalle}
              />
              {/* Una grabación conservada cuya identidad no está confirmada no es
                  «inválida» ni está corrupta: se dice qué pasa exactamente, para que no
                  sorprenda que falte en las comparaciones. */}
              {pendientes.map(({ b, id }) => (
                <div
                  key={b.id}
                  className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]"
                  data-testid="identidad-pendiente"
                >
                  <p className="flex items-center gap-2 text-sm font-semibold text-[var(--text)] mb-1">
                    <Info className="w-4 h-4 text-[#38bdf8]" />
                    {/* Qué prueba es: con varias en el historial, un aviso suelto no dice
                        a cuál se refiere. */}
                    <span>{etiquetaPrueba(b)}:</span>
                    {id.aviso}
                  </p>
                  <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                    {id.explicacion}
                  </p>
                </div>
              ))}
              {/* Con una sola grabación no hay grupos que comparar: el selector no
                  aparecería más que para decir que falta todo. */}
              {benchmarks.length >= 2 && (
                <SelectorDeGrupos
                  benchmarks={benchmarks}
                  identidades={identidades}
                  resultado={seleccionProtegida}
                  onComparar={comparacionUnificada.comparar}
                  puedeCompararAhora={comparacionUnificada.puedeComparar}
                  descripcion={
                    // [C.1.D.2 · R4] No se presenta como veredicto lo que aún no consta.
                    consultaIdentidad === 'fallida'
                      ? 'No se pudo consultar la identidad de las pruebas. No se puede comparar hasta reintentarlo.'
                      : consultaIdentidad === 'pendiente'
                        ? 'Consultando la identidad de las pruebas…'
                        : 'Marca las pruebas que quieras comparar: una por lado compara esas dos; varias, el conjunto.'
                  }
                />
              )}

              {/* Resultado del **conjunto**. Solo cuando la composición vigente es de
                  grupos: un 1+1 se presenta con la tarjeta de pareja, que es la evaluación
                  que se pidió. */}
              {comparacionUnificada.operacion === 'grupos' &&
                comparacionUnificada.seleccion.hayResultadoVigente &&
                comparacionUnificada.seleccion.estado.tipo === 'resultado' &&
                comparacionUnificada.seleccion.estado.filas.some(
                  (r) => r.referencia.validas + r.candidata.validas > 0
                ) && (
                  <GroupComparisonCard
                    rows={comparacionUnificada.seleccion.estado.filas}
                    evaluacion={comparacionUnificada.seleccion.estado.evaluacion}
                  />
                )}

              {/* Resultado de la **pareja**. Desde 6.5.D.2 se puede guardar aquí mismo,
                  reutilizando el mecanismo existente: la evaluación que se persiste es
                  exactamente la que se está presentando, calculada por Rust. */}
              {comparacionUnificada.operacion === 'individual' &&
                comparacionUnificada.seleccion.hayResultadoVigente &&
                comparacionUnificada.seleccion.estado.tipo === 'individual' && (
                  <ComparisonResultCard
                    evaluacion={comparacionUnificada.seleccion.estado.confirmacion.evaluacion}
                    comparison={comparacionUnificada.seleccion.estado.confirmacion.comparacion}
                    title="Resultado de la comparación"
                  >
                    {/* La duda sobre un intento anterior se dice antes que el botón: con el
                        resultado en duda no se ofrece repetir, porque podría chocar con el
                        duplicado y el usuario no sabría cuál de los dos estados es el real.
                        Son los mismos textos y el mismo criterio que en Benchmarks. */}
                    {guardadoPerdidoComparacion?.tipo === 'desconocido' && (
                      <p className="w-full mt-4 p-3 rounded-lg text-xs font-semibold bg-[var(--caution-bg)] border border-caution/50 text-[var(--caution)] flex items-start gap-2">
                        <AlertTriangle className="w-4 h-4 shrink-0" />
                        No se pudo confirmar si esta comparación se guardó. Abre
                        «Comparaciones guardadas» antes de intentarlo otra vez: si está, ya no
                        hace falta.
                      </p>
                    )}
                    {guardadoPerdidoComparacion?.tipo === 'par_existente' && (
                      <p className="w-full mt-4 p-3 rounded-lg text-xs font-semibold bg-[var(--caution-bg)] border border-caution/50 text-[var(--caution)] flex items-start gap-2">
                        <AlertTriangle className="w-4 h-4 shrink-0" />
                        Ya hay una comparación guardada de estas dos pruebas, pero no se pudo
                        confirmar si es la de este intento. Ábrela en «Comparaciones
                        guardadas» para ver qué quedó registrado.
                      </p>
                    )}
                    <button
                      type="button"
                      onClick={guardarDesdeAqui}
                      disabled={!sePuedeGuardarPareja || isParejaGuardada}
                      className={`w-full sm:w-auto sm:min-w-[260px] sm:max-w-[300px] mx-auto mt-4 px-4 py-3 rounded-lg text-sm font-semibold transition-all duration-200 flex items-center justify-center gap-2 ${
                        isParejaGuardada
                          ? 'bg-compatible/10 text-[var(--compatible)] border border-compatible/40 cursor-default'
                          : 'bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] disabled:opacity-50 disabled:cursor-not-allowed'
                      }`}
                    >
                      {isParejaGuardada ? (
                        <>
                          <Check className="w-4 h-4" />
                          Guardada en Comparaciones
                        </>
                      ) : (
                        <>
                          <Save className="w-4 h-4" />
                          {guardandoComparacion ? 'Guardando…' : 'Guardar comparación'}
                        </>
                      )}
                    </button>
                  </ComparisonResultCard>
                )}
            </>
          )}
          </>
          )}
        </div>

        <footer className="px-6 py-4 border-t border-[var(--border)] bg-[var(--surface)] shrink-0 flex items-center justify-between gap-3 rounded-b-2xl">
          <p className="text-[11px] text-[var(--text-dim)] leading-relaxed">
            Pulsa «Ver detalle» en cada grabación para consultar sus datos, su comando y su
            identidad sin salir de esta vista.
          </p>
          <button
            type="button"
            onClick={medirSiSePuede}
            disabled={navegacionBloqueada}
            className="shrink-0 flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {vacio ? 'Medir la primera' : 'Medir una prueba nueva'}
            <ArrowRight className="w-4 h-4" />
          </button>
        </footer>
      </div>

      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}
      {toast && (
        <div className="fixed bottom-6 right-6 px-4 py-2.5 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl text-sm font-semibold text-white z-[60]">
          {toast}
        </div>
      )}
    </section>
  );
}
