// One of the processor path's threads: the engine's module over its worker's memory.
import init, { runThread } from './engine.js';

onmessage = async ({ data: [module, memory, job] }) => {
    await init({ module_or_path: module, memory });
    runThread(job);
    close();
};
