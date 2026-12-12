// Makes a genuine Vector 0.5.2 profile by driving the installed Tauri app over WebView2's CDP port:
// its own createAccount() and PIN setup, then two notes to self. Writes seed.json beside the data.
//   node seed.mjs <data dir> <out json>
import { chromium } from 'playwright-core';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dataDir, outJson] = process.argv.slice(2);
const PIN = '123456';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let browser;
for (let i = 0; i < 60 && !browser; i++) {
  try { browser = await chromium.connectOverCDP('http://127.0.0.1:9222'); } catch { await sleep(1000); }
}
if (!browser) throw new Error('no CDP endpoint');
let page;
for (let i = 0; i < 60 && !page; i++) {
  page = browser.contexts().flatMap((c) => c.pages()).find((p) => p.url().includes('tauri.localhost'));
  if (!page) await sleep(1000);
}
if (!page) throw new Error('no Vector page');
page.on('console', (m) => console.log(`[page] ${m.text()}`));
await page.waitForFunction(() => typeof window.createAccount === 'function' && window.__TAURI__, null, { timeout: 60000 });
await sleep(3000);
console.log('version', await page.evaluate(() => window.__TAURI__.app.getVersion()));

await page.evaluate(() => window.createAccount());
await sleep(5000);
const active = join(dataDir, 'active_account');
const npubNow = () => (existsSync(active) ? readFileSync(active, 'utf8').trim() : '');
// The PIN pad takes typed digits: once to choose, once to confirm.
for (const round of [1, 2]) {
  for (const d of PIN) { await page.keyboard.press(d); await sleep(150); }
  await sleep(2500);
  console.log(`pin round ${round}`);
}
for (let i = 0; i < 20 && !npubNow(); i++) await sleep(1000);
if (!npubNow()) {
  console.log('typed PIN did not land; calling setup_encryption as the pad does');
  await page.evaluate(async (pin) => {
    await window.__TAURI__.core.invoke('setup_encryption', { password: pin, securityType: 'pin' });
    window.login();
  }, PIN);
  for (let i = 0; i < 30 && !npubNow(); i++) await sleep(1000);
}
const npub = npubNow();
if (!npub.startsWith('npub1')) throw new Error('no account was made');
console.log('account', npub);
await sleep(8000);

const notes = ['Rehearsal note one', 'Rehearsal note two'];
for (const content of notes) {
  const r = await page.evaluate(([receiver, content]) =>
    window.__TAURI__.core.invoke('message', { receiver, content, repliedTo: '' }).then((x) => JSON.stringify(x), (e) => `ERR ${e}`), [npub, content]);
  console.log('message', r.slice(0, 200));
  await sleep(3000);
}
await sleep(10000);
writeFileSync(outJson, JSON.stringify({ npub, pin: PIN, notes }, null, 2));
await browser.close().catch(() => {});
