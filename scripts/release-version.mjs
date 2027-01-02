// Decide the next release version and write it into every manifest.
//
// The release workflow runs this on every push to main, so the GitHub Release
// tag `vX.Y.Z` always equals the version reported by the binary.
//
// Bump rule (conventional commits since the previous `vX.Y.Z` tag):
//   `BREAKING CHANGE:` footer or `type!:` subject -> major
//   any `feat` commit                             -> minor
//   otherwise                                     -> patch
//
// Prints the next version on stdout. `--write` updates the manifests.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';

const WRITE = process.argv.includes('--write');

const git = (args) => {
    try {
        return execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
    } catch {
        return '';
    }
};

const parse = (v) => v.split('.').map(Number);
const cmp = (a, b) => {
    const pa = parse(a);
    const pb = parse(b);
    for (let i = 0; i < 3; i++) if (pa[i] !== pb[i]) return pa[i] - pb[i];
    return 0;
};
const bump = (v, kind) => {
    const [M, m, p] = parse(v);
    if (kind === 'major') return `${M + 1}.0.0`;
    if (kind === 'minor') return `${M}.${m + 1}.0`;
    return `${M}.${m}.${p + 1}`;
};

const cargoToml = readFileSync('Cargo.toml', 'utf8');
const pkgSectionMatch = cargoToml.match(/\[package\]([\s\S]*?)(?=\n\[|$)/);
const pkgSection = pkgSectionMatch ? pkgSectionMatch[1] : cargoToml;
const cargoName = (pkgSection.match(/^name = "([^"]+)"/m) || [])[1];
const cargoVersion = (pkgSection.match(/^version = "([^"]+)"/m) || [])[1];
if (!cargoName || !cargoVersion) throw new Error('Cargo.toml missing [package] name or version');

const tags = git(['tag', '--list', 'v[0-9]*'])
    .split('\n')
    .map((t) => t.trim().replace(/^v/, ''))
    .filter((v) => /^\d+\.\d+\.\d+$/.test(v));
const sortedTags = [...tags].sort(cmp);
const lastTag = sortedTags.length ? `v${sortedTags[sortedTags.length - 1]}` : '';
const recorded = [...sortedTags, cargoVersion].sort(cmp);
const floor = recorded.length ? recorded[recorded.length - 1] : cargoVersion;

const log = git(
    lastTag ? ['log', `${lastTag}..HEAD`, '--format=%s%x00%b%x01'] : ['log', '-40', '--format=%s%x00%b%x01'],
);
let kind = 'patch';
for (const entry of log.split('\x01')) {
    const [subject = '', body = ''] = entry.split('\x00');
    const subj = subject.trim();
    if (!subj) continue;
    if (/^[a-zA-Z]+(\([^)]*\))?!:/.test(subj) || /BREAKING[ -]CHANGE:/.test(body)) {
        kind = 'major';
        break;
    }
    if (/^feat(\([^)]*\))?:/.test(subj) && kind !== 'major') kind = 'minor';
}

let next = bump(floor, kind);
if (cmp(cargoVersion, next) > 0) next = cargoVersion;

if (WRITE) {
    const updatedCargo = cargoToml.replace(
        /(\[package\][\s\S]*?^version = ")[^"]+(")/m,
        `$1${next}$2`,
    );
    writeFileSync('Cargo.toml', updatedCargo);

    const lock = readFileSync('Cargo.lock', 'utf8');
    const esc = cargoName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const lockRe = new RegExp(`(name = "${esc}"\\nversion = ")[^"]+(")`);
    const updatedLock = lock.replace(lockRe, `$1${next}$2`);
    if (updatedLock === lock) throw new Error(`Cargo.lock has no ${cargoName} package block`);
    writeFileSync('Cargo.lock', updatedLock);

    if (existsSync('package.json')) {
        const raw = readFileSync('package.json', 'utf8');
        const pkg = JSON.parse(raw);
        if (typeof pkg.version === 'string') {
            const indent = raw.includes('\n    "') ? 4 : 2;
            pkg.version = next;
            writeFileSync('package.json', `${JSON.stringify(pkg, null, indent)}\n`);
        }
    }
    if (existsSync('package-lock.json')) {
        const raw = readFileSync('package-lock.json', 'utf8');
        const lockJson = JSON.parse(raw);
        if (typeof lockJson.version === 'string') {
            const indent = raw.includes('\n    "') ? 4 : 2;
            lockJson.version = next;
            if (lockJson.packages && lockJson.packages[''] && typeof lockJson.packages[''].version === 'string') {
                lockJson.packages[''].version = next;
            }
            writeFileSync('package-lock.json', `${JSON.stringify(lockJson, null, indent)}\n`);
        }
    }
}

console.log(next);
