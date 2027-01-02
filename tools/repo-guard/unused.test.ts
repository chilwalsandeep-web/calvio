// Run: node --test tools/repo-guard/unused.test.ts
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const check = fileURLToPath(new URL('unused.ts', import.meta.url));
function run(files: Record<string, string>) {
  const dir = mkdtempSync(join(tmpdir(), 'unused-'));
  execFileSync('git', ['init', '-q'], { cwd: dir });
  for (const [path, body] of Object.entries(files)) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), body);
  }
  const r = spawnSync('node', [check, dir], { encoding: 'utf8' });
  rmSync(dir, { recursive: true, force: true });
  return r;
}

const used = {
  'src/index.ts': 'import * as A from "./a.ts";\nimport type { Env } from "./a.ts";\nexport default { fetch: (env: any) => A.go(env.KEY) };\n',
  'src/a.ts': 'export type Env = {\n  KEY?: string;\n};\nexport const go = (k: string) => k;\n',
  'migrations/1.sql': 'CREATE TABLE notes (\n  body TEXT\n);\n',
  'src/db.ts': 'export const q = "SELECT body FROM notes";\n',
  'src/theme.ts': 'export const css = `:root { --ink: #000; } .card { color: var(--ink); }`;\nexport const html = `<div class="card">`;\n',
  'package.json': '{ "dependencies": { "left": "1" } }',
  'src/use.ts': 'import "left";\n',
};
const wired = { ...used, 'src/index.ts': used['src/index.ts'] + 'import { q } from "./db.ts";\nimport { css, html } from "./theme.ts";\nimport "./use.ts";\n' };

test('passes when everything is reached', () => {
  const r = run(wired);
  assert.equal(r.status, 0, r.stdout);
});

test('finds each kind of unused thing', () => {
  const r = run({
    ...wired,
    'src/lost.ts': 'export const lost = 1;\n',
    'src/a.ts': 'export type Env = {\n  KEY?: string;\n  GONE?: string;\n};\nexport const go = (k: string) => k;\nexport const never = 1;\n',
    'src/a.test.ts': 'import { never } from "./a.ts";\n',
    'migrations/2.sql': 'ALTER TABLE notes ADD COLUMN stale TEXT;\nCREATE TABLE ghosts (\n  id TEXT\n);\n',
    'src/theme.ts': used['src/theme.ts'].replace('.card {', '.old { margin: 0 } .card {').replace('--ink: #000;', '--ink: #000; --spare: 0;'),
    'package.json': '{ "dependencies": { "left": "1", "right": "1" } }',
    'src/words/en.ts': 'export const SENTENCES = [\n  "Nobody says this",\n] as const;\n',
  });
  assert.equal(r.status, 1);
  for (const line of ['file src/lost.ts', 'export src/a.ts never', 'setting src/a.ts GONE', 'column notes.stale', 'table ghosts', 'css-class src/theme.ts .old', 'css-var src/theme.ts --spare', 'package package.json right', 'sentence src/words/en.ts "Nobody says this"'])
    assert.ok(r.stdout.includes(line), `${line}\n${r.stdout}`);
});

test('an allowance with nothing to allow fails', () => {
  const r = run({ ...wired, 'tools/repo-guard/unused-allow.txt': 'file src/nothing.ts # reason\n' });
  assert.match(r.stdout, /stale-allow/);
  assert.equal(r.status, 1);
});

test('the hosted Worker entry, and what only it imports, count as reached', () => {
  const r = run({ ...wired, 'src/hosted.ts': 'import { hook } from "./hooks.ts";\nexport default hook;\n', 'src/hooks.ts': 'export const hook = 1;\n' });
  assert.equal(r.status, 0, r.stdout);
});

test('a guest sentence that only the Rust says counts, but not one only its tests say', () => {
  const r = run({
    ...wired,
    'src/words/en.ts': 'export const ERRORS = [\n  "Ask {name} for a link",\n  "Only a test says this",\n] as const;\n',
    'crates/server/src/polls.rs': 'fn ask(who: &str) -> String {\n    format!("Ask {who} for a link")\n}\n\n#[cfg(test)]\nmod tests {\n    const S: &str = "Only a test says this";\n}\n',
  });
  assert.doesNotMatch(r.stdout, /for a link/);
  assert.match(r.stdout, /sentence src\/words\/en\.ts "Only a test says this"/);
});
