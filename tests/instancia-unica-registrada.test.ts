/**
 * Guardia del registro de instancia única en el backend.
 *
 * Reabrir el gestor de sesión trae al frente la ventana que ya está gracias a
 * `tauri-plugin-single-instance`, registrado en `lib.rs`. Si alguien saca ese
 * registro, o el callback deja de traer la ventana al frente, la app vuelve a
 * levantar un segundo backend y otro WebKit sin que nada falle al compilar.
 * Ver Vasak-OS/.github#60.
 */

import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const RAIZ = join(fileURLToPath(new URL('.', import.meta.url)), '..');
const LIB_RS = join(RAIZ, 'src-tauri', 'src', 'lib.rs');

describe('registro de instancia única en lib.rs', () => {
	const fuente = readFileSync(LIB_RS, 'utf8');

	test('hay un lib.rs con contenido para mirar', () => {
		expect(fuente.trim().length).toBeGreaterThan(0);
	});

	test('el gestor registra el plugin de instancia única', () => {
		expect(fuente).toContain('tauri_plugin_single_instance::init(');
	});

	test('la segunda invocación trae al frente la ventana existente', () => {
		const inicio = fuente.indexOf('tauri_plugin_single_instance::init(');
		expect(inicio).toBeGreaterThanOrEqual(0);
		const siguiente = fuente.indexOf('.plugin(', inicio);
		const callback = fuente.slice(
			inicio,
			siguiente === -1 ? undefined : siguiente,
		);
		expect(callback).toContain('instancia_unica::traer_al_frente(app)');
	});

	test('el módulo de instancia única está declarado', () => {
		expect(fuente).toMatch(/pub mod instancia_unica;/);
	});
});
