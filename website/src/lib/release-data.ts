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
  | { status: 'fresh' | 'cached'; release: Release }
  | { status: 'loading' | 'not-found' | 'unavailable'; release: null };

export function checksumCommand(name: string): string {
  return "Get-FileHash -LiteralPath '.\\" + name.replace(/'/g, "''") + "' -Algorithm SHA256";
}
