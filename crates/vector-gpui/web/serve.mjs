import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
const root = path.resolve(process.argv[2] || 'www');
const port = Number(process.argv[3] || 8791);
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.ttf': 'font/ttf', '.png': 'image/png', '.json': 'application/json', '.svg': 'image/svg+xml', '.ico': 'image/x-icon', '.webmanifest': 'application/manifest+json', '.css': 'text/css', '.mp3': 'audio/mpeg' };
http.createServer((req, res) => {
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
