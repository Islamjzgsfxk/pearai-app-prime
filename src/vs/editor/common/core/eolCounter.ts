/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *  Licensed under the MIT License. See License.txt in the project root for license information.
 *--------------------------------------------------------------------------------------------*/

import { CharCode } from '../../../base/common/charCode.js';
import { Lazy } from '../../../base/common/lazy.js';
import { eolCounterWasm } from './eolCounterWasm.js';

export const enum StringEOL {
	Unknown = 0,
	Invalid = 3,
	LF = 1,
	CRLF = 2
}

type EOLCount = [number, number, number, StringEOL];

interface EOLCounterExports extends WebAssembly.Exports {
	readonly memory: WebAssembly.Memory;
	buffer_ptr(): number;
	buffer_capacity(): number;
	count_eol(length: number): void;
}

const rustCounter = new Lazy(() => {
	try {
		const bytes = Uint8Array.from(atob(eolCounterWasm), char => char.charCodeAt(0));
		const module = new WebAssembly.Module(bytes);
		const { exports } = new WebAssembly.Instance(module);
		const counter = exports as EOLCounterExports;
		return {
			buffer: new Uint16Array(counter.memory.buffer, counter.buffer_ptr(), counter.buffer_capacity()),
			count: counter.count_eol,
		};
	} catch {
		// Some browser hosts disallow compiling WebAssembly via their CSP.
		return undefined;
	}
});

export function countEOL(text: string): EOLCount {
	// Keep short editor edits on the direct path to avoid copying into WebAssembly.
	const counter = text.length >= 512 ? rustCounter.value : undefined;
	if (!counter) {
		return countEOLInJavaScript(text);
	}

	let eolCount = 0;
	let firstLineLength = text.length;
	let lastLineStart = 0;
	let eol = StringEOL.Unknown;

	for (let start = 0; start < text.length;) {
		let end = Math.min(start + counter.buffer.length, text.length);
		// A CRLF spanning two chunks must reach Rust as a single delimiter.
		if (end < text.length && text.charCodeAt(end - 1) === CharCode.CarriageReturn && text.charCodeAt(end) === CharCode.LineFeed) {
			end--;
		}
		for (let i = start; i < end; i++) {
			counter.buffer[i - start] = text.charCodeAt(i);
		}

		counter.count(end - start);
		const count = counter.buffer[0];
		if (count !== 0) {
			if (eolCount === 0) {
				firstLineLength = start + counter.buffer[1];
			}
			eolCount += count;
			lastLineStart = end - counter.buffer[2];
			eol |= counter.buffer[3];
		}
		start = end;
	}

	return [eolCount, firstLineLength, text.length - lastLineStart, eol];
}

function countEOLInJavaScript(text: string): EOLCount {
	let eolCount = 0;
	let firstLineLength = 0;
	let lastLineStart = 0;
	let eol: StringEOL = StringEOL.Unknown;
	for (let i = 0, len = text.length; i < len; i++) {
		const chr = text.charCodeAt(i);

		if (chr === CharCode.CarriageReturn) {
			if (eolCount === 0) {
				firstLineLength = i;
			}
			eolCount++;
			if (i + 1 < len && text.charCodeAt(i + 1) === CharCode.LineFeed) {
				// \r\n... case
				eol |= StringEOL.CRLF;
				i++; // skip \n
			} else {
				// \r... case
				eol |= StringEOL.Invalid;
			}
			lastLineStart = i + 1;
		} else if (chr === CharCode.LineFeed) {
			// \n... case
			eol |= StringEOL.LF;
			if (eolCount === 0) {
				firstLineLength = i;
			}
			eolCount++;
			lastLineStart = i + 1;
		}
	}
	if (eolCount === 0) {
		firstLineLength = text.length;
	}
	return [eolCount, firstLineLength, text.length - lastLineStart, eol];
}
