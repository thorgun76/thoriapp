/** @type {import('tailwindcss').Config} */

// Colores del tema (ver src/index.css) con soporte de opacidad.
//
// `rgb(var(--x-rgb) / <alpha-value>)` es lo que hace que `bg-action/10`,
// `border-error/30` o `shadow-action/20` compilen. Con `bg-[var(--action)]/10`
// Tailwind no puede aplicar el modificador a un `var()` y descarta la clase.
const alpha = (name) => `rgb(var(--${name}-rgb) / <alpha-value>)`;

// Escala tipográfica única (fase 6.2).
//
// Antes no había escala: se escribían tamaños sueltos y convivían 36 usos de
// `text-[10px]` y 141 de `text-[11px]` (medidos al cerrar la fase), que a 10-11 px
// con `--text-dim` no se leían.
//
// Ojo con un matiz que costó una corrección: esto **solo** afecta a las clases de la
// escala (`xs`, `sm`, `base`…). Los valores arbitrarios `text-[10px]` y
// `text-[11px]` son literales en Tailwind y siguen compilando a 10 px y 11 px aunque
// se toque `fontSize` aquí (se ve en el CSS generado: `text-\[10px\]{font-size:10px}`).
// Por eso los usos que sí importaban se cambiaron a `text-xs` uno por uno en los
// componentes, y no se “arreglaron” cambiando esta configuración.
//
// `base` (14 px) es el texto habitual; `sm` (13 px) el secundario; `xs` (12 px) los
// metadatos. Los títulos se toman de `lg` (18 px) y `2xl` (24 px).
const escalaTexto = {
  xs: ['0.75rem', { lineHeight: '1.15rem' }], // 12 px
  sm: ['0.8125rem', { lineHeight: '1.25rem' }], // 13 px
  base: ['0.875rem', { lineHeight: '1.4rem' }], // 14 px
  lg: ['1.125rem', { lineHeight: '1.6rem' }], // 18 px
  xl: ['1.25rem', { lineHeight: '1.75rem' }], // 20 px
  '2xl': ['1.5rem', { lineHeight: '1.9rem' }], // 24 px
  '3xl': ['1.875rem', { lineHeight: '2.25rem' }], // 30 px
};

export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      fontSize: escalaTexto,
      colors: {
        action: alpha('action'),
        'action-fg': alpha('action-fg'),
        'toggle-knob': alpha('toggle-knob'),
        compatible: alpha('compatible'),
        pruebas: alpha('pruebas'),
        'pruebas-hover': alpha('pruebas-hover'),
        caution: alpha('caution'),
        error: alpha('error'),
        // Metales de los niveles de ProtonDB (platino casi blanco, plata gris).
        platinum: alpha('platinum'),
        silver: alpha('silver'),
        bronze: alpha('bronze'),
        border: alpha('border'),
        'text-muted': alpha('text-muted'),
      },
    },
  },
  plugins: [],
};
