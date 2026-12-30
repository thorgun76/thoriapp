import { useEffect, useState } from 'react';
import { useIdioma } from '../i18n/ContextoIdioma';

export interface SectionLink {
  /** `id` del elemento al que salta. */
  id: string;
  label: string;
}

/**
 * Índice de subsecciones de la pestaña activa.
 *
 * Las pestañas de un juego son listas largas (anti-cheat, requisitos, ProtonDB,
 * parámetros…) y había que bajar a ciegas. Aquí cada entrada lleva a su bloque.
 *
 * Tiene **dos modos**, y `resaltarActiva` los elige:
 *
 * - `true` (predeterminado): además de saltar, marca la sección visible. Es lo que
 *   necesita Compatibilidad, donde el índice acompaña a una lista larga y el resaltado
 *   ayuda a saber por dónde se va. Ese modo observa el scroll con un
 *   `IntersectionObserver` que no declara `root`: se queda con el valor por defecto del
 *   navegador, que es la ventana de nivel superior.
 * - `false`: índice de accesos rápidos, sin resaltado permanente. Todas las entradas se
 *   ven igual y ninguna queda marcada. No se crea `IntersectionObserver` ni se emite
 *   `aria-current`: sin resaltado no hay estado que anunciar, y mantener el observer
 *   solo para no pintarlo sería trabajo invisible.
 *
 * En Juegos se usa `false` por una **decisión UX**, no porque el salto fallara: la
 * evidencia real confirmó que ambos accesos desplazaban a posiciones distintas y
 * correctas. Lo que no se veía era el resaltado, porque la barra sale de la zona visible
 * al desplazarse; marcarla no aportaba nada y sin marca no hay nada que pueda parecer
 * que no responde. Compatibilidad conserva el modo con resaltado.
 *
 * Nota para quien retome el modo con resaltado: el desempate del observer
 * (`sort` por `top`) elige la sección más alta visible, de modo que con dos bloques
 * contiguos y `scroll-mt` pequeño la marca puede volver a la anterior. Es un defecto
 * estructural conocido, **sin impacto real acreditado en Compatibilidad**; no se corrige
 * aquí para no cambiar el comportamiento de quien ya lo usa.
 */
export function SectionNav({
  sections,
  resaltarActiva = true,
}: {
  sections: SectionLink[];
  /**
   * Marca la entrada de la sección visible. `true` por defecto, para no cambiar el
   * comportamiento de quien ya lo usaba.
   */
  resaltarActiva?: boolean;
}) {
  const { t } = useIdioma();
  const [active, setActive] = useState(sections[0]?.id ?? '');

  // Marca la sección visible. Se escucha el contenedor con scroll de la vista de
  // juego, no `window`: el <main> es quien desplaza.
  useEffect(() => {
    // En modo accesos rápidos no hay resaltado: no se observa nada.
    if (!resaltarActiva) return;
    if (sections.length === 0) return;
    // Sin IntersectionObserver (WebViews antiguos, jsdom en los tests) el índice
    // sigue funcionando para saltar; solo se pierde el resaltado automático.
    if (typeof IntersectionObserver === 'undefined') return;

    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((e) => e.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top)[0];
        if (visible?.target.id) setActive(visible.target.id);
      },
      // La franja superior es la que manda: es donde está mirando el usuario.
      { rootMargin: '-80px 0px -60% 0px', threshold: 0 }
    );

    for (const section of sections) {
      const el = document.getElementById(section.id);
      if (el) observer.observe(el);
    }

    return () => observer.disconnect();
    // `resaltarActiva` entra en las dependencias a propósito: si cambia, el efecto se
    // rehace y la limpieza desconecta el observer anterior. Sin él, apagar el resaltado
    // dejaría vivo el observer que lo enciende.
  }, [sections.map((s) => s.id).join(','), resaltarActiva]);

  if (sections.length < 2) return null;

  const jump = (id: string) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    // En modo accesos rápidos no hay entrada «activa»: nada que recordar.
    if (resaltarActiva) setActive(id);
  };

  return (
    <nav
      aria-label={t('sectionNav.label')}
      className="flex flex-wrap items-center gap-1.5 -mt-2 mb-4"
    >
      {sections.map((section) => {
        // Sin resaltado, ninguna entrada está «activa»: todas llevan el estilo neutro.
        const activa = resaltarActiva && active === section.id;
        return (
          <button
            key={section.id}
            onClick={() => jump(section.id)}
            aria-current={activa ? 'true' : undefined}
            className={`text-xs px-2.5 py-1 rounded-full border transition-colors ${
              activa
                ? 'bg-action/15 text-[var(--action)] border-action/30 font-semibold'
                : 'bg-[var(--surface)] text-[var(--text-muted)] border-[var(--border)] hover:text-[var(--text)]'
            }`}
          >
            {section.label}
          </button>
        );
      })}
    </nav>
  );
}
