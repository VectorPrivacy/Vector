import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
const root = path.resolve(process.argv[2] || 'www');
const port = Number(process.argv[3] || 8791);
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.ttf': 'font/ttf', '.png': 'image/png', '.json': 'application/json', '.svg': 'image/svg+xml', '.ico': 'image/x-icon', '.webmanifest': 'application/manifest+json', '.css': 'text/css', '.mp3': 'audio/mpeg' };
// Mini App origins, `<partition>.xdc.<vector host>`: only the host page, its script, the service
// worker and the bridge template; the worker serves the app out of its package.
const XDC_FILES = new Set(['host.html', 'host.js', 'sw.js', 'bridge.js']);
function serveMiniAppOrigin(req, res, vectorHost) {
    const name = new URL(req.url, 'http://x').pathname.replace(/^\/__vector\//, '');
    if (!XDC_FILES.has(name) || !req.url.startsWith('/__vector/')) { res.writeHead(404); return res.end(); }
    const file = path.join(root, '__vector', name);
    if (!fs.existsSync(file)) { res.writeHead(404); return res.end(); }
    res.writeHead(200, {
        'Content-Type': types[path.extname(name)] || 'application/octet-stream',
        'Cross-Origin-Embedder-Policy': 'require-corp',
        'Cross-Origin-Resource-Policy': 'cross-origin',
        'Origin-Agent-Cluster': '?1',
        'Cache-Control': 'no-cache',
        'X-Content-Type-Options': 'nosniff',
        'Content-Security-Policy': `default-src 'self'; script-src 'self'; style-src 'unsafe-inline'; frame-ancestors http://${vectorHost}`,
        'Service-Worker-Allowed': '/',
    });
    fs.createReadStream(file).pipe(res);
}

http.createServer((req, res) => {
    const app = /^[a-z0-9-]+\.xdc\.(.+)$/i.exec(req.headers.host || '');
    if (app) return serveMiniAppOrigin(req, res, app[1]);
    let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (p.endsWith('/')) p += 'index.html';
    // Models live outside the build, as on the server: WHISPER_MODELS=<dir>, TRANSLATE_MODELS=<dir>.
    const dirs = { '/models/whisper/': process.env.WHISPER_MODELS, '/models/translate/': process.env.TRANSLATE_MODELS };
    const prefix = Object.keys(dirs).find((k) => dirs[k] && p.startsWith(k));
    const base = prefix ? path.resolve(dirs[prefix]) : root;
    const file = path.join(base, prefix ? p.slice(prefix.length) : p);
    if (!file.startsWith(base) || !fs.existsSync(file)) { res.writeHead(404); return res.end(); }
    res.writeHead(200, {
        'Content-Type': types[path.extname(file)] || 'application/octet-stream',
        'Cross-Origin-Opener-Policy': 'same-origin',
        'Cross-Origin-Embedder-Policy': 'require-corp',
        'Cache-Control': 'no-store',
    });
    fs.createReadStream(file).pipe(res);
}).listen(port, '127.0.0.1', () => console.log(`http://127.0.0.1:${port}`));
