// Vector Web's service worker must read Community pushes as the Rust side does, and refuse
// what it can't prove. Run: node --test scripts/test-web-bells.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import '../web/bells.js';

const v = JSON.parse(readFileSync(new URL('../crates/vector-push/src/bell/tests/worker.json', import.meta.url)));
const { read, describe } = globalThis.__vectorBells;
const C = 'c'.repeat(64);
const state = (over = {}) => ({
    privacy: 'full',
    bells: {
        secret: v.secret,
        lines: [{ hint: v.hint, line: v.line, bodies: [v.body], community: C, channels: { [v.chan]: { id: 'd'.repeat(64), name: 'general' } } }],
        communities: { [C]: { name: 'Rust Club', names: { [v.npub]: 'Alice' } } },
    },
    ...over,
});
const bend = (data, at) => {
    const b = Buffer.from(data.c, 'base64url');
    b[(at + b.length) % b.length] ^= 1;
    return { ...data, c: b.toString('base64url') };
};

test('a message under the key it holds', async () => {
    const s = await read(v.known, state().bells);
    assert.deepEqual(s, { npub: v.npub, channel: 'd'.repeat(64), community: C, text: 'hey, ça va?', file: false, more: 0 });
});

test('a message under a key wrapped to it since', async () => {
    assert.equal((await read(v.wrapped, state().bells)).text, 'a new key');
});

test('nothing it cannot prove', async () => {
    const { bells } = state();
    for (const data of [v.known, v.wrapped]) {
        for (const at of [0, 9, 20, 27, 40, 60, 100, -1, -40]) {
            assert.equal(await read(bend(data, at), bells).catch(() => null), null, `byte ${at}`);
        }
    }
    assert.equal(await read(v.known, { ...bells, lines: [{ ...bells.lines[0], line: '0'.repeat(64) }] }), null, "another line's");
    assert.equal(await read(v.known, { ...bells, lines: [{ ...bells.lines[0], channels: {} }] }), null, 'a Channel gone since');
    assert.equal(await describe(v.known, null), null);
});

test('worded as the app does, privacy included', async () => {
    const at = async (over) => { const d = await describe(v.known, state(over)); return [d.title, d.body]; };
    assert.deepEqual(await at(), ['Alice - Rust Club', 'hey, ça va?']);
    assert.deepEqual(await at({ privacy: 'hide_content' }), ['Alice - Rust Club', 'Sent a message']);
    assert.deepEqual(await at({ privacy: 'hide_sender' }), ['Rust Club', 'hey, ça va?']);
    assert.deepEqual(await at({ privacy: 'hide_all' }), ['Vector', 'You received a message']);
    assert.equal((await describe(v.known, state())).chat, 'd'.repeat(64));
});

test('nothing from somebody this account is not to hear', async () => {
    const s = state();
    s.bells.communities[C].quiet = [v.npub];
    assert.equal(await describe(v.known, s), null);
    s.bells.communities[C].quiet = ['e'.repeat(64)];
    assert.ok(await describe(v.known, s));
});
