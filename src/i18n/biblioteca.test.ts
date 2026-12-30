import { describe, expect, it } from 'vitest';
import type { ResumenInstalado } from '../hooks/useLibrary';
import { mensajeResultadoBiblioteca, recuentoPruebas, recuentoComparaciones } from './biblioteca';
import { en, es, mismoMensaje, resolverMensaje, translator } from './recursos';

const fuentes = ['steam', 'lutris', 'heroic', 'heronite'] as const;
const resumen = (extra: Partial<ResumenInstalado> = {}): ResumenInstalado => ({
  steam: 0, externosVisibles: 0, porLauncher: { steam: 0, lutris: 0, heroic: 0, heronite: 0 },
  totalVisible: 0, vacioConfirmado: false, coberturaLimitada: false,
  falloIpc: false, falloProcesamiento: false, falloPreparacion: false, externosAceptados: 0,
  ...extra,
});
const tEs = translator('es');
const tEn = translator('en');

describe('8.E.2.B · presentación de biblioteca', () => {
  it('paridad de claves y parámetros ES/EN', () => {
    expect(Object.keys(en).sort()).toEqual(Object.keys(es).sort());
    const params = (s: string) => (s.match(/\{[a-zA-Z][a-zA-Z0-9_]*\}/g) ?? []).sort();
    for (const key of Object.keys(en) as (keyof typeof en)[]) expect(params(en[key])).toEqual(params(es[key]));
  });
  it('pluraliza cero, uno y varios sin modificar datos', () => {
    expect(recuentoPruebas(tEs, 0)).toBe('0 pruebas guardadas');
    expect(recuentoPruebas(tEs, 1)).toBe('1 prueba guardada');
    expect(recuentoPruebas(tEn, 1)).toBe('1 saved benchmark');
    expect(recuentoComparaciones(tEs, 12345)).toBe('12.345 comparaciones guardadas');
    expect(recuentoComparaciones(tEn, 12345)).toBe('12,345 saved comparisons');
    expect(recuentoComparaciones(tEn, 0)).toBe('0 saved comparisons');
  });
  it('el aviso singular es reactivo y conserva la instantánea aceptada', () => {
    const r = resumen({ steam: 1, totalVisible: 1, porLauncher: { steam: 1, lutris: 0, heroic: 0, heronite: 0 } });
    const m = mensajeResultadoBiblioteca(r, fuentes);
    expect(mismoMensaje(m, mensajeResultadoBiblioteca(r, fuentes))).toBe(true);
    r.porLauncher.steam = 2;
    expect(resolverMensaje(m, tEs)).toBe('✓ Biblioteca actualizada: 1 juego (1 de steam)');
    expect(resolverMensaje(m, tEn)).toBe('✓ Library updated: 1 game (1 from steam)');
    expect(mismoMensaje(m, mensajeResultadoBiblioteca(r, fuentes))).toBe(false);
  });
  it('mantiene el orden de fuentes y separadores regionales', () => {
    const m = mensajeResultadoBiblioteca(resumen({ totalVisible: 12346, steam: 12345, externosVisibles: 1, porLauncher: { steam: 12345, lutris: 1, heroic: 0, heronite: 0 } }), fuentes);
    expect(resolverMensaje(m, tEs)).toBe('✓ Biblioteca actualizada: 12.346 juegos (12.345 de steam, 1 de lutris)');
    expect(resolverMensaje(m, tEn)).toBe('✓ Library updated: 12,346 games (12,345 from steam, 1 from lutris)');
  });
  it('distingue vacío confirmado de cero con cobertura incierta', () => {
    const m = mensajeResultadoBiblioteca(resumen({ coberturaLimitada: true }), fuentes);
    expect(resolverMensaje(m, tEs)).toContain('no hay juegos que mostrar con los datos disponibles');
    expect(resolverMensaje(m, tEn)).not.toContain('no installed games were found');
    expect(resolverMensaje(mensajeResultadoBiblioteca(resumen(), fuentes), tEs)).not.toContain('no se encontró ningún juego instalado');
    expect(resolverMensaje(mensajeResultadoBiblioteca(resumen({ vacioConfirmado: true }), fuentes), tEs)).toBe('✓ Biblioteca actualizada: no se encontró ningún juego instalado');
  });
  it('prioriza fallos sobre éxito y no cambia los datos originales', () => {
    expect(mensajeResultadoBiblioteca(resumen({ falloIpc: true, falloProcesamiento: true }), fuentes).key).toBe('library.scanIpcToast');
    expect(mensajeResultadoBiblioteca(resumen({ falloPreparacion: true }), fuentes).key).toBe('library.scanProcessingWarning');
    expect(mensajeResultadoBiblioteca(resumen({ falloProcesamiento: true }), fuentes).key).toBe('library.scanProcessingWarning');
    expect(tEn('library.copyCommand', { name: 'Juego {count} 12345' })).toBe('Copy command for «Juego {count} 12345»');
  });
});
