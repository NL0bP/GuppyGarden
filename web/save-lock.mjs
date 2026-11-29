// Browsers release the lock when the owning document is discarded.
export async function withSaveLock(manager, run) {
    if (!manager) return run(false);

    let started = false;
    try {
        return await manager.request('guppy-garden/writer', { ifAvailable: true }, lock => {
            started = true;
            return run(Boolean(lock));
        });
    } catch (error) {
        if (started) throw error;
        return run(false);
    }
}
