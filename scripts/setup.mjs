// `npm run setup`: gets the tools that are neither a crate nor an npm package. Exact versions, checked before unpacking.
// Changes nothing outside this folder.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const TOOLS = [
  {
    name: "cargo-deny-0.22.3-x86_64-pc-windows-msvc.tar.gz",
    url: "https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-pc-windows-msvc.tar.gz",
    sha256: "244ce1116e926a0c16dec32fffcaac92f6580c14768c8609c3be6861291d724c",
  },
];
const FOLDER = ".tools";
// Windows brings it along. Another `tar` on the PATH may not know Windows' paths.
const TAR = join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe");

const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");

mkdirSync(FOLDER, { recursive: true });
for (const { name, url, sha256 } of TOOLS) {
  const archive = join(FOLDER, name);
  if (!existsSync(archive) || hash(readFileSync(archive)) !== sha256) {
    const answer = await fetch(url);
    if (!answer.ok) throw new Error(`${url} answered ${answer.status}`);
    const bytes = Buffer.from(await answer.arrayBuffer());
    if (hash(bytes) !== sha256)
      throw new Error(`${name} is not the file that was expected: its SHA-256 is ${hash(bytes)}`);
    writeFileSync(archive, bytes);
  }
  // The program lies in a folder with the name of the archive. Without that folder its path has no version in it.
  execFileSync(TAR, ["-xzf", archive, "-C", FOLDER, "--strip-components=1"]);
  console.log(`${name}: ready`);
}
