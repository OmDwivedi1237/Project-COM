// Shared by the throwaway Section 0 scripts. Real course data never goes inside this public repo.
import { mkdirSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const repoDir = resolve(dirname(fileURLToPath(import.meta.url)), '..');

export function privateDir(env = process.env) {
  const dir = resolve(env.CANVAS_PRIVATE_DIR || join(homedir(), 'canvas-private'));
  const fromRepo = relative(repoDir, dir);
  const isOutside = isAbsolute(fromRepo) || fromRepo === '..' || fromRepo.startsWith(`..${sep}`);
  if (!isOutside) throw new Error('The private folder is inside the repo, which is public. Set CANVAS_PRIVATE_DIR to a folder outside it.');
  mkdirSync(dir, { recursive: true });
  return dir;
}

export function writeText(path, text) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text, 'utf8');
}

export const writeJson = (path, data) => writeText(path, `${JSON.stringify(data, null, 2)}\n`);

export const isMain = (metaUrl) => Boolean(process.argv[1]) && resolve(process.argv[1]) === fileURLToPath(metaUrl);

/** Runs a script's main function, and shows a problem as one line instead of a stack. */
export async function runMain(main) {
  try {
    await main(process.argv.slice(2));
  } catch (error) {
    console.error(`Stopped: ${error.message}`);
    process.exitCode = 1;
  }
}

// The PowerShell scripts ask for the folder this way, so the rule above exists only once.
if (isMain(import.meta.url)) runMain(() => console.log(privateDir()));
