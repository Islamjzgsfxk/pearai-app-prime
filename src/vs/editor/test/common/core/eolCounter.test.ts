/*---------------------------------------------------------------------------------------------
 *  Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/

import assert from 'assert';
import { countEOL, StringEOL } from '../../../common/core/eolCounter.js';
import { ensureNoDisposablesAreLeakedInTestSuite } from '../../../../base/test/common/utils.js';

suite('EOL counter', () => {
	ensureNoDisposablesAreLeakedInTestSuite();

	test('counts UTF-16 code units in edited text', () => {
		assert.deepStrictEqual(countEOL('اب😀\r\nx'), [1, 4, 1, StringEOL.CRLF]);
		const text = 'اب😀'.repeat(200);
		assert.deepStrictEqual(countEOL(text), [0, 800, 800, StringEOL.Unknown]);
		assert.deepStrictEqual(countEOL(text + '\r\n😀'), [1, 800, 2, StringEOL.CRLF]);
	});

	test('preserves CRLF across a WebAssembly buffer boundary', () => {
		const prefix = 'a'.repeat(16 * 1024 - 1);
		const suffix = 'ب'.repeat(16 * 1024);
		assert.deepStrictEqual(countEOL(prefix + '\r\n' + suffix), [1, prefix.length, suffix.length, StringEOL.CRLF]);
		assert.deepStrictEqual(countEOL(prefix + '\r\n' + suffix + '\nxy'), [2, prefix.length, 2, StringEOL.Invalid]);
	});

	test('recognizes lone CR and empty final lines', () => {
		const prefix = 'x'.repeat(16 * 1024);
		assert.deepStrictEqual(countEOL(prefix + '\rx\r'), [2, prefix.length, 0, StringEOL.Invalid]);
	});
});
