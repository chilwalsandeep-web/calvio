// Fails when something in the repo is reached by nothing: files, exports, packages, settings, tables, columns,
// guest sentences, CSS classes and variables. Unused locals and parameters are tsc's job (noUnusedLocals).
// It reads names, not types, so it errs towards "used". Keep a real exception in unused-allow.txt, with its reason.
//   node tools/repo-guard/unused.ts [repo folder]
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, normalize } from 'node:path/posix'; // git names files with /, on Windows too
import { fileURLToPath } from 'node:url';

const root = process.argv[2] ?? fileURLToPath(new URL('../..', import.meta.url));
const tracked = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard'], { cwd: root, encoding: 'utf8' })
  .split('\n').filter((f) => f && existsSync(join(root, f)));
const read = new Map<string, string>();
const text = (f: string) => read.get(f) ?? read.set(f, readFileSync(join(root, f), 'utf8')).get(f)!;
const found: string[] = [];
const report = (kind: string, what: string) => found.push(`${kind} ${what}`);

const code = tracked.filter((f) => /\.(ts|tsx|mjs|js)$/.test(f) && !/^tools\/(repo-guard|checks)\//.test(f));
const isTest = (f: string) => /\.(test|spec|fake|bench)\.[tj]sx?$/.test(f);
// Where running starts. Anything else has to be imported from one of these.
const isEntry = (f: string) => /(^|\/)(index\.ts|hosted\.ts|main\.tsx)$|(^|\/)(tools|zapier)\/|\.config\.ts$|\.d\.ts$/.test(f);

/** The file an import names, or null for a package. `@/` is the web folder. */
function resolve(from: string, spec: string): string | null {
  let base: string;
  if (spec.startsWith('.')) base = normalize(join(dirname(from), spec));
  else if (spec.startsWith('@/')) base = from.slice(0, from.indexOf('web/') + 4) + spec.slice(2);
  else return null;
  return ['', '.ts', '.tsx', '/index.ts'].map((e) => base + e).find((f) => tracked.includes(f)) ?? null;
}

const IMPORT = /\b(?:import|export)\s+(?:type\s+)?([\w*\s{},$]*?)\s*from\s*["']([^"']+)["']|\bimport\s*\(\s*["']([^"']+)["']\s*\)|\bimport\s+["']([^"']+)["']/g;
const uses = new Map<string, Set<string>>(); // file -> names others take from it; '*' for all of it
const edges = new Map<string, string[]>();
for (const from of code) {
  const src = text(from);
  for (const [, clause = '', spec, dynamic, bare] of src.matchAll(IMPORT)) {
    const to = resolve(from, spec ?? dynamic ?? bare);
    if (!to) continue;
    edges.set(from, [...(edges.get(from) ?? []), to]);
    if (isTest(from)) continue;
    const names = uses.get(to) ?? uses.set(to, new Set()).get(to)!;
    const star = clause.match(/\*\s*as\s+([\w$]+)/)?.[1];
    if (dynamic) names.add('*');
    else if (star) {
      const dotted = [...src.matchAll(new RegExp(`\\b${star}\\.([\\w$]+)`, 'g'))].map((m) => m[1]);
      // Passed around whole, so any of it may be used.
      if (new RegExp(`\\b${star}\\b(?![.\\w$])`, 'g').test(src.replace(/import[^\n]*\n/g, ''))) names.add('*');
      for (const n of dotted) names.add(n);
    } else if (clause.trim() === '*') names.add('*');
    else for (const part of clause.match(/\{([^}]*)\}/)?.[1]?.split(',') ?? []) names.add(part.trim().replace(/^type\s+/, '').split(/\s+as\s+/)[0]);
  }
}

const reached = new Set<string>();
const walk = (f: string) => { if (!reached.has(f)) { reached.add(f); (edges.get(f) ?? []).forEach(walk); } };
code.filter(isEntry).forEach(walk);
for (const f of code) if (!reached.has(f) && !isTest(f)) report('file', f);

for (const f of code.filter((f) => !isTest(f) && !isEntry(f))) {
  const src = text(f);
  for (const [, name] of src.matchAll(/^export\s+(?:async\s+)?(?:function\*?|const|let|class|type|interface|enum)\s+([\w$]+)/gm)) {
    if (uses.get(f)?.has(name) || uses.get(f)?.has('*')) continue;
    // Used inside its own file: the code is live, only the `export` is spare. Not reported.
    if (src.match(new RegExp(`(?<![\\w$])${name.replace(/\$/g, '\\$')}(?![\\w$])`, 'g'))!.length > 1) continue;
    report('export', `${f} ${name}`);
  }
}

const everything = (skip: (f: string) => boolean = () => false) =>
  tracked.filter((f) => /\.(ts|tsx|mjs|js|rs|css|json|jsonc|toml|sh|html|yml)$/.test(f) && !/lock/.test(f) && !skip(f)).map(text).join('\n');
const word = (w: string, hay: string) => new RegExp(`(?<![\\w-])${w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![\\w-])`).test(hay);

for (const pkg of tracked.filter((f) => f.endsWith('package.json'))) {
  const json = JSON.parse(text(pkg));
  const dir = pkg.slice(0, -'package.json'.length);
  const hay = everything((f) => !f.startsWith(dir) || f === pkg) + JSON.stringify(json.scripts ?? {});
  for (const name of Object.keys({ ...json.dependencies, ...json.devDependencies })) {
    // A command line tool is called by its short name, and types by the package they type.
    const short = name === '@tauri-apps/cli' ? 'tauri' : name === 'typescript' ? 'tsc' : name.replace(/^@types\/(.*)/, '$1');
    if (!new RegExp(`["'\`]${name}(/[^"'\`]*)?["'\`]`).test(hay) && !word(short, hay)) report('package', `${pkg} ${name}`);
  }
}

const production = everything((f) => isTest(f) || /(^|\/)(migrations|tools)\/|wrangler|package\.json|\.css$/.test(f));
const ENV = /export type Env = \{([\s\S]*?)\n\};/g;
const reading = production.replace(ENV, ''); // the declaration is not a use
for (const f of code) {
  const env = [...text(f).matchAll(ENV)][0]?.[1];
  for (const [, name] of env?.replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '').matchAll(/(?:^|;)\s*([A-Z][A-Z0-9_]*)\??:/gm) ?? [])
    if (!new RegExp(`\\.${name}\\b|\\{[^}]*\\b${name}\\b[^}]*\\}|["']${name}["']`).test(reading)) report('setting', `${f} ${name}`);
}

const migrations = tracked.filter((f) => /migrations\/.*\.sql$/.test(f)).sort().map((f) => text(f).replace(/--.*$/gm, '')).join('\n');
const gone = new Set([...migrations.matchAll(/DROP TABLE\s+(?:IF EXISTS\s+)?(\w+)|RENAME TO\s+(\w+)/gi)].flatMap((m) => m[1] ?? []));
for (const [, table, body] of migrations.matchAll(/CREATE TABLE\s+(?:IF NOT EXISTS\s+)?(\w+)\s*\(([\s\S]*?)\n?\)[^,)]*;/gi)) {
  if (/_new$|_old$/.test(table) || gone.has(table)) continue;
  if (!word(table, production)) { report('table', table); continue; }
  for (const [, column] of body.matchAll(/(?:^|,)\s*([a-z_]+)\s+(?:TEXT|INTEGER|REAL|BLOB)/gim))
    if (!word(column, production)) report('column', `${table}.${column}`);
}
for (const [, table, column] of migrations.matchAll(/ALTER TABLE\s+(\w+)\s+ADD\s+(?:COLUMN\s+)?(\w+)/gi))
  if (!gone.has(table) && !word(column, production)) report('column', `${table}.${column}`);

// Guests' sentences are their own English key, so one that no other file holds is never said.
// Errors are matched by shape: a {gap} there is a ${…} in the code that throws it, or a {…} in Rust.
const plain = (t: string) => t.replace(/\\+(["'`])/g, '$1');
// Rust keeps its tests at the end of the file, and what's only said there doesn't count either.
const rust = plain(tracked.filter((f) => /^crates\/server\/src\/.*\.rs$/.test(f)).map((f) => text(f).split('\n#[cfg(test)]')[0]).join('\n'));
for (const list of tracked.filter((f) => f.endsWith('words/en.ts'))) {
  const ts = plain(code.filter((f) => !f.includes('/words/') && !isTest(f)).map(text).join('\n')), said = ts + '\n' + rust;
  const gapped = ts.replace(/\$\{(?:[^{}]|\{[^{}]*\})*\}/g, '{}') + '\n' + rust.replace(/\{\w*\}/g, '{}');
  for (const block of text(list).matchAll(/export const (?:SENTENCES|ERRORS) = \[([\s\S]*?)\n\]/g))
    for (const [, , sentence] of block[1].matchAll(/^\s*(["'`])((?:\\.|(?!\1).)*)\1,?\s*$/gm))
      if (!said.includes(plain(sentence)) && !gapped.includes(plain(sentence).replace(/\{\w+\}/g, '{}'))) report('sentence', `${list} ${JSON.stringify(sentence)}`);
}

// Our own classes and variables. Tailwind's theme names (--color-x becomes bg-x) are left to Tailwind.
const styled = tracked.filter((f) => f.endsWith('.css') || /(^|\/)theme\.ts$/.test(f));
const allStyle = styled.map(text).join('\n');
const allCode = code.filter((f) => !isTest(f)).map(text).join('\n') + tracked.filter((f) => f.endsWith('.html')).map(text).join('\n');
for (const f of styled) {
  const css = text(f).replace(/\/\*[\s\S]*?\*\/|url\([^)]*\)|@import[^;]*;|@theme[^{]*\{[^}]*\}/g, '');
  for (const name of new Set([...css.matchAll(/(--[a-z][\w-]*)\s*:/g)].map((m) => m[1])))
    if (!allStyle.includes(`var(${name}`) && !allCode.includes(name + ')') && !allCode.includes(`(${name}`)) report('css-var', `${f} ${name}`);
  for (const name of new Set([...css.matchAll(/(?<=[\s,{}>+~\w\])])\.([a-z][\w-]*)(?=[^{};]*\{)/gi)].map((m) => m[1]))) {
    // In theme.ts the rules sit beside the markup, so the selectors themselves don't count as a use.
    const elsewhere = allCode.replace(new RegExp(`\\.${name}(?![\\w-])(?=[^{};"'\`<]*\\{)`, 'g'), '');
    // Some names are put together, as in `state-${s}`, so a shared start counts.
    if (!word(name, elsewhere) && !(name.includes('-') && elsewhere.includes(name.slice(0, name.lastIndexOf('-') + 1) + '${'))) report('css-class', `${f} .${name}`);
  }
}

const allowFile = join(root, 'tools/repo-guard/unused-allow.txt');
const allowed = new Set((existsSync(allowFile) ? readFileSync(allowFile, 'utf8') : '').split('\n').map((l) => l.split('#')[0].trim()).filter(Boolean));
const left = found.filter((f) => !allowed.delete(f));
for (const f of left) console.log(f);
for (const stale of allowed) console.log(`stale-allow ${stale}`);
console.log(left.length || allowed.size ? `UNUSED: ${left.length} found, ${allowed.size} stale allowance(s)` : 'No unused code found');
process.exit(left.length || allowed.size ? 1 : 0);
