import type { Link } from "../lib/types";
import { openExternal } from "../platform/open";

export function LinkList({ links, max = 4 }: { links: Link[]; max?: number }) {
  if (!links.length) return null;
  return (
    <ul className="links">
      {links.slice(0, max).map((l) => (
        <li key={l.url + l.title}>
          <a href={l.url} onClick={(e) => { e.preventDefault(); void openExternal(l.url); }}>
            {l.title}
          </a>
        </li>
      ))}
    </ul>
  );
}

export function ExtLink({ url, children }: { url: string; children: React.ReactNode }) {
  return (
    <a href={url} onClick={(e) => { e.preventDefault(); void openExternal(url); }}>
      {children}
    </a>
  );
}
