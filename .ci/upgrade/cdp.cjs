// Drives v0.5.2's webview the way its Updates page does: opt into Beta Updates, check, install.
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
(async () => {
  let target;
  for (let i = 0; i < 30 && !target; i++) {
    const list = await fetch('http://127.0.0.1:9222/json').then((r) => r.json()).catch(() => []);
    target = list.find((t) => t.type === 'page');
    if (!target) await sleep(2000);
  }
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = () => no(new Error('no socket')); });
  const waiting = new Map();
  let id = 0;
  ws.onmessage = (m) => { const d = JSON.parse(m.data); waiting.get(d.id)?.(d); };
  ws.onclose = () => { for (const f of waiting.values()) f({ closed: true }); };
  const run = (expression) => new Promise((ok) => {
    waiting.set(++id, ok);
    ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
  }).then((d) => {
    if (d.closed) return 'the app ended';
    if (d.result?.exceptionDetails) return 'threw: ' + JSON.stringify(d.result.exceptionDetails.exception).slice(0, 300);
    return d.result?.result?.value;
  });
  const android = process.argv[2] === 'check_app_update';
  const args = android ? '{ beta: true }' : "{ channel: 'preview' }";
  await run("localStorage.setItem('beta_updates', 'true')");
  const info = await run(`window.__TAURI__.core.invoke('${process.argv[2]}', ${args})`);
  console.log('update check:', JSON.stringify(info));
  if (!info?.available) process.exit(3);
  const install = android ? "invoke('download_and_install_update', { beta: true })" : "invoke('install_channel_update')";
  const out = await Promise.race([run(`window.__TAURI__.core.${install}`), sleep(240000).then(() => 'still running after 240s')]);
  console.log('install:', JSON.stringify(out));
  process.exit(0);
})().catch((e) => { console.log('driver error:', e.message); process.exit(1); });
