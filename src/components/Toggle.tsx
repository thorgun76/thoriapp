/**
 * Interruptor de encendido/apagado, con el mismo aspecto que el del resto de la app
 * (el de "Editar comando manualmente").
 *
 * Va aparte de la fila que lo usa porque lo importante es que **sea idéntico** en todas
 * partes: un interruptor con otra forma o con otro tamaño lee como si fuera otra cosa.
 */
export function Toggle({
  checked,
  onChange,
  label,
  disabled,
  indeterminate = false,
  carrilActivo = 'bg-[var(--toggle-on)]',
  carrilParcial = 'bg-[var(--toggle-on-parcial)]',
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  /**
   * Nombre accesible. Obligatorio: el interruptor no lleva texto dentro, así que sin
   * esto sería un botón anónimo en el orden de tabulación y en un lector de pantalla.
   */
  label: string;
  disabled?: boolean;
  /**
   * El ajuste está puesto **en parte** del comando: hay otra aparición que Thoriapp no
   * controla. Se pinta encendido (porque de verdad está en la línea) con una marca
   * distinta, y `aria-checked="mixed"` lo anuncia como parcial.
   *
   * No se usa para «cargando»: mientras el motor responde el toggle se queda pulsable
   * (deshabilitarlo lo teñía de `opacity-50` y hacía parpadear toda la lista) y la
   * tarjeta solo se marca con `aria-busy`, sin cambio visual.
   */
  indeterminate?: boolean;
  /**
   * Carril activo alternativo, como clase de token CSS. Por defecto el violeta
   * (`--toggle-on`). Solo lo usa el observador de procesos para conservar su identidad
   * verde: es un cambio de **color**, no de forma ni de comportamiento, así que no
   * amplía la API con nada nuevo más allá de esto.
   */
  carrilActivo?: string;
  /**
   * Carril del estado parcial. Por defecto el mismo violeta con alfa
   * (`--toggle-on-parcial`), que es el caso de los ajustes. Se declara aparte para que
   * un carril propio —el verde del observador— no tenga que compartir la atenuación
   * del violeta: si el suyo es opaco, el parcial se sigue leyendo por `aria-checked` y
   * por la posición del indicador, sin inventarle un tono que nadie ha elegido.
   */
  carrilParcial?: string;
}) {
  return (
    <button
      type="button"
      onClick={() => onChange(!checked)}
      disabled={disabled}
      className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors duration-200 ease-in-out focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--surface)] disabled:opacity-50 disabled:cursor-not-allowed ${
        indeterminate
          ? // Parcial: se atenúa **el color del carril**, no el botón. Antes era
            // `opacity-80` en el botón entero, y esa opacidad arrastraba también el
            // indicador y el anillo de foco; el indicador compuesto caía a 3,38:1
            // (3,44:1 sobre `--surface`) en vez de los 4,31:1 reales. Aquí la
            // atenuación va en el alfa del propio carril (`--toggle-on-parcial`), así
            // que solo se aclara el fondo: el indicador y el anillo quedan opacos.
            carrilParcial
          : checked
            ? carrilActivo
            : 'bg-[var(--border)]'
      }`}
      role="switch"
      aria-checked={indeterminate ? 'mixed' : checked}
      aria-label={label}
    >
      <span
        className={`inline-block h-4 w-4 transform rounded-full transition-transform duration-200 ease-in-out ${
          // Indicador claro en **todos** los estados, siempre opaco. Sobre los carriles
          // reales da 3,32:1 (violeta activo), 4,31:1 (parcial), 3,88:1 (observador) y
          // 10,51:1 (apagado). El estado lo distingue el carril, no el círculo. Antes
          // era oscuro en activo y parcial; se descartó al unificar los interruptores.
          // Siempre opaco: la atenuación del parcial no lo toca.
          'bg-[var(--toggle-knob)]'
        } ${checked ? 'translate-x-6' : 'translate-x-1'}`}
      />
    </button>
  );
}
