// Test 0D: a tiny page on this PC, to see if the phone can reach it. It listens on this PC only;
// "tailscale serve" is what lets your own phone in.
import { appendFileSync, mkdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { join } from 'node:path';
import { isMain, privateDir, runMain } from './lib.mjs';

const PORT = 8787;
const INTERNET_LIMIT_MS = 5000;

export function createPhoneServer({ logTap, hasInternet, startedAt = new Date() }) {
  return createServer(async (request, response) => {
    if (request.method === 'POST' && request.url === '/tap') {
      logTap();
      response.end('Tap received');
    } else if (request.method === 'GET' && request.url === '/') {
      response.setHeader('content-type', 'text/html; charset=utf-8');
      response.setHeader('cache-control', 'no-store');
      const lines = ['It works', `PC time: ${new Date().toLocaleString()}`, `Started: ${startedAt.toLocaleString()}`, `Internet: ${await hasInternet() ? 'yes' : 'no'}`];
      response.end(`<!doctype html><meta name="viewport" content="width=device-width"><title>Phone test</title><h1>${lines[0]}</h1>${lines.slice(1).map((line) => `<p>${line}</p>`).join('')}`);
    } else {
      response.statusCode = 404;
      response.end();
    }
  });
}

async function hasInternet() {
  try {
    await fetch('https://ntfy.sh', { method: 'HEAD', signal: AbortSignal.timeout(INTERNET_LIMIT_MS) });
    return true;
  } catch {
    return false;
  }
}

function main() {
  const folder = join(privateDir(), 'phone');
  mkdirSync(folder, { recursive: true });
  const logTap = () => {
    const line = `${new Date().toISOString()} tap A arrived at the PC`;
    appendFileSync(join(folder, 'log.txt'), `${line}\n`);
    console.log(line);
  };
  const server = createPhoneServer({ logTap, hasInternet });
  server.on('error', (error) => { console.error(`Stopped: port ${PORT} can't be used (${error.code}).`); process.exitCode = 1; });
  server.listen(PORT, '127.0.0.1', () => console.log(`Running. On this PC: http://127.0.0.1:${PORT}`));
}

if (isMain(import.meta.url)) runMain(main);
