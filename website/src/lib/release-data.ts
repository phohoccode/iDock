const repoUrl = 'https://github.com/phohoccode/iDock';
export const repository = {
  repoOwner: 'phohoccode', repoName: 'iDock', repoUrl, releasesUrl: repoUrl + '/releases',
};

export const noteGroups = ['features', 'improvements', 'fixes', 'performance', 'important'] as const;
export type NoteGroup = typeof noteGroups[number];
export type Notes = Partial<Record<NoteGroup, string[]>>;
export type PackageId = 'installer' | 'portable' | 'exe' | 'arm64';

export interface ReleaseAsset {
  name: string;
  size: number;
  url: string;
  sha256: string | null;
  checksumConflict: boolean;
}

export interface Release {
  id: number;
  tag: string;
  version: string;
  name: string;
  date: string;
  url: string;
  packages: Partial<Record<PackageId, ReleaseAsset>>;
  documents: ReleaseAsset[];
  notes: { en: Notes; vi: Notes };
}

export type ReleaseState =
  | { status: 'fresh' | 'cached'; release: Release; prerelease?: Release | null }
  | { status: 'loading' | 'not-found' | 'unavailable'; release: null; prerelease?: Release | null };

const semverPattern = /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z.-]+))?$/;

export function compareSemver(a: string, b: string): number {
  const ma = semverPattern.exec(a.trim());
  const mb = semverPattern.exec(b.trim());
  if (!ma || !mb) return 0;
  for (let i = 1; i <= 3; i++) {
    const diff = Number(ma[i]) - Number(mb[i]);
    if (diff !== 0) return diff > 0 ? 1 : -1;
  }
  const pa = ma[4];
  const pb = mb[4];
  if (!pa && !pb) return 0;
  if (!pa) return 1;
  if (!pb) return -1;
  const ida = pa.split('.');
  const idb = pb.split('.');
  const len = Math.max(ida.length, idb.length);
  for (let i = 0; i < len; i++) {
    const x = ida[i];
    const y = idb[i];
    if (x === undefined) return -1;
    if (y === undefined) return 1;
    const xNum = /^\d+$/.test(x);
    const yNum = /^\d+$/.test(y);
    if (xNum && yNum) {
      const diff = Number(x) - Number(y);
      if (diff !== 0) return diff > 0 ? 1 : -1;
    } else if (xNum !== yNum) {
      return xNum ? -1 : 1;
    } else if (x !== y) {
      return x < y ? -1 : 1;
    }
  }
  return 0;
}

export function isNewerPrerelease(
  prerelease: Release | null | undefined,
  stable: Release | null | undefined,
): prerelease is Release {
  if (!prerelease) return false;
  if (!stable) return true;
  return compareSemver(prerelease.version, stable.version) > 0;
}

export function checksumCommand(name: string): string {
  return "Get-FileHash -LiteralPath '.\\" + name.replace(/'/g, "''") + "' -Algorithm SHA256";
}
