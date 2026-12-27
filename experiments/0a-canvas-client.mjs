// The only code in Section 0 that talks to Canvas. It can only read (GET), one request at a time.
const REQUEST_LIMIT_MS = 30_000;
const MAX_BUSY_RETRIES = 5;
const MAX_FAULT_RETRIES = 2;
const MAX_REDIRECTS = 5;

export class TokenRefused extends Error {}

const defaultSleep = (ms) => new Promise((done) => setTimeout(done, ms));
const nextLink = (header) => header?.match(/<([^>]+)>\s*;\s*rel="next"/)?.[1] ?? null;

export function createClient({ origin, token, fetch = globalThis.fetch, sleep = defaultSleep }) {
  const authorization = { Authorization: `Bearer ${token}` };
  const rateHeaders = new Set();

  function ownUrl(address) {
    const url = new URL(address, `${origin}/api/v1/`);
    if (url.origin !== origin) throw new Error('Refused to send the token to an address outside your Canvas.');
    return url;
  }

  /** One GET with retries. Returns { ok, status, body, next }, and never throws for a bad answer. */
  async function get(address) {
    const url = ownUrl(address);
    let busy = 0;
    let faults = 0;
    for (;;) {
      let response;
      let text;
      try {
        response = await fetch(url, { method: 'GET', headers: authorization, redirect: 'manual', signal: AbortSignal.timeout(REQUEST_LIMIT_MS) });
        text = await response.text();
      } catch {
        if (faults++ < MAX_FAULT_RETRIES) { await sleep(1000 * 2 ** faults); continue; }
        return { ok: false, status: 'no connection' };
      }
      for (const name of response.headers.keys()) if (/rate-limit|retry-after|request-cost/i.test(name)) rateHeaders.add(name);

      const { status } = response;
      if (status === 429 || (status === 403 && /rate limit/i.test(text))) {
        if (busy++ >= MAX_BUSY_RETRIES) return { ok: false, status: 'too many requests' };
        await sleep(1000 * (Number(response.headers.get('retry-after')) || 2 ** busy));
        continue;
      }
      if (status >= 500) {
        if (faults++ < MAX_FAULT_RETRIES) { await sleep(1000 * 2 ** faults); continue; }
        return { ok: false, status };
      }
      if (status !== 200) return { ok: false, status };
      try {
        return { ok: true, status, body: JSON.parse(text), next: nextLink(response.headers.get('link')) };
      } catch {
        return { ok: false, status: 'answer was not data' };
      }
    }
  }

  /** Reads every page of a list. A list that breaks off halfway is an error, never a short list. */
  async function list(address) {
    const items = [];
    const seen = new Set();
    let next = address;
    while (next) {
      if (seen.has(next)) return { ok: false, status: 'pages go in a circle' };
      seen.add(next);
      const page = await get(next);
      if (!page.ok) return items.length ? { ok: false, status: `broke off: ${page.status}` } : page;
      if (!Array.isArray(page.body)) return { ok: false, status: 'answer was not a list' };
      items.push(...page.body);
      next = page.next;
    }
    return { ok: true, status: 200, body: items };
  }

  /** Reads a file and keeps nothing. Canvas may send us to another host, which never gets the token. */
  async function measureFile(address, maxBytes) {
    let url = new URL(address, origin);
    let leftCanvas = false;
    for (let hop = 0; hop <= MAX_REDIRECTS; hop++) {
      if (url.protocol !== 'https:') return { ok: false, status: 'not https', leftCanvas };
      const isCanvas = url.origin === origin;
      leftCanvas ||= !isCanvas;
      try {
        const response = await fetch(url, { method: 'GET', headers: isCanvas ? authorization : {}, redirect: 'manual', signal: AbortSignal.timeout(REQUEST_LIMIT_MS) });
        const target = response.headers.get('location');
        if (response.status >= 300 && response.status < 400 && target) { url = new URL(target, url); continue; }
        if (response.status !== 200) return { ok: false, status: response.status, leftCanvas };
        let bytes = 0;
        for await (const chunk of response.body) {
          bytes += chunk.length;
          if (bytes > maxBytes) return { ok: false, status: 'larger than Canvas said', leftCanvas };
        }
        return { ok: true, status: 200, bytes, leftCanvas };
      } catch {
        return { ok: false, status: 'no connection', leftCanvas };
      }
    }
    return { ok: false, status: 'too many redirects', leftCanvas };
  }

  /** Turns an answer into readable, empty, blocked or error. Stops everything if the token died. */
  async function judge(result) {
    if (result.ok) {
      const count = Array.isArray(result.body) ? result.body.length : 1;
      return { state: count ? 'readable' : 'empty', count };
    }
    if (result.status === 401 && (await get('users/self')).status === 401) throw new TokenRefused('Canvas stopped accepting the token partway. Make a new one and run this again.');
    return { state: [401, 403, 404].includes(result.status) ? 'blocked' : 'error', code: result.status };
  }

  return { get, list, measureFile, judge, rateHeaders };
}
