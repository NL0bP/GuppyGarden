import assert from 'node:assert/strict';
import test from 'node:test';
import { withSaveLock } from '../web/save-lock.mjs';

test('a busy writer lock opens the second aquarium read-only immediately', async () => {
    const busy = {
        request(name, options, enter) {
            assert.equal(name, 'guppy-garden/writer');
            assert.equal(options.ifAvailable, true);
            return enter(null);
        },
    };
    assert.equal(await withSaveLock(busy, writable => writable), false);
});

test('the first aquarium holds the exclusive writer lock for the entire session', async () => {
    let exit;
    let held = false;
    const granted = {
        async request(_name, _options, enter) {
            held = true;
            try { return await enter({ mode: 'exclusive' }); }
            finally { held = false; }
        },
    };
    const running = withSaveLock(granted, writable => {
        assert.equal(writable, true);
        return new Promise(resolve => { exit = resolve; });
    });
    await Promise.resolve();
    assert.equal(held, true);
    exit();
    await running;
    assert.equal(held, false);
});

test('an unavailable or denied lock still allows a read-only game', async () => {
    const denied = { async request() { throw new Error('Access denied'); } };
    for (const manager of [undefined, denied]) {
        assert.equal(await withSaveLock(manager, writable => writable), false);
    }
});

test('an error inside the running game propagates without launching a second game', async () => {
    const granted = { request(_name, _options, enter) { return enter({}); } };
    let launches = 0;
    await assert.rejects(withSaveLock(granted, () => {
        launches++;
        throw new Error('Game startup failed');
    }), /Game startup failed/);
    assert.equal(launches, 1);
});
