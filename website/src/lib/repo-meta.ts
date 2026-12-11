import fs from 'node:fs';
import path from 'node:path';

export interface ChangelogSection {
  heading: string;
  items: string[];
}

export interface ChangelogEntry {
  version: string;
  tag: string;
  date: string;
  sections: ChangelogSection[];
}

export interface RepoMetadata {
  version: string;
  tag: string;
  rustVersion: string;
  license: string;
  repoOwner: string;
  repoName: string;
  repoUrl: string;
  releasesUrl: string;
  changelog: ChangelogEntry[];
}

function readRepoFile(relativePath: string): string {
  const candidates = [
    path.resolve(process.cwd(), '..', relativePath),
    path.resolve(process.cwd(), relativePath),
  ];
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      return fs.readFileSync(candidate, 'utf8');
    }
  }
  return '';
}

function parseChangelog(raw: string): ChangelogEntry[] {
  const entries: ChangelogEntry[] = [];
  const lines = raw.split(/\r?\n/);
  let currentEntry: ChangelogEntry | null = null;
  let currentSection: ChangelogSection | null = null;

  for (const line of lines) {
    const versionMatch = line.match(/^##\s+\[(v?[\d.]+)\]\s*-\s*(.+)$/);
    if (versionMatch) {
      if (currentEntry) entries.push(currentEntry);
      const rawTag = versionMatch[1].trim();
      const version = rawTag.replace(/^v/, '');
      currentEntry = {
        version,
        tag: `v${version}`,
        date: versionMatch[2].trim(),
        sections: [],
      };
      currentSection = null;
      continue;
    }

    const sectionMatch = line.match(/^###\s+(.+)$/);
    if (sectionMatch && currentEntry) {
      currentSection = {
        heading: sectionMatch[1].trim(),
        items: [],
      };
      currentEntry.sections.push(currentSection);
      continue;
    }

    const itemMatch = line.match(/^-\s+(.+)$/);
    if (itemMatch && currentEntry) {
      if (!currentSection) {
        currentSection = { heading: 'Highlights', items: [] };
        currentEntry.sections.push(currentSection);
      }
      currentSection.items.push(itemMatch[1].trim());
    }
  }

  if (currentEntry) entries.push(currentEntry);
  return entries;
}

export function loadRepoMetadata(): RepoMetadata {
  const cargoToml = readRepoFile('Cargo.toml');
  const changelogMd = readRepoFile('CHANGELOG.md');

  const versionMatch = cargoToml.match(/^version\s*=\s*"([^"]+)"/m);
  const rustVerMatch = cargoToml.match(/^rust-version\s*=\s*"([^"]+)"/m);
  const licenseMatch = cargoToml.match(/^license\s*=\s*"([^"]+)"/m);
  const repoMatch = cargoToml.match(/^repository\s*=\s*"([^"]+)"/m);

  const version = versionMatch?.[1] ?? '0.2.0';
  const rustVersion = rustVerMatch?.[1] ?? '1.94';
  const license = licenseMatch?.[1]?.replace(' OR ', ' / ') ?? 'MIT / Apache-2.0';
  const repoUrl = repoMatch?.[1] ?? 'https://github.com/phohoccode/iDock';
  const changelog = parseChangelog(changelogMd);

  return {
    version,
    tag: `v${version}`,
    rustVersion,
    license,
    repoOwner: 'phohoccode',
    repoName: 'iDock',
    repoUrl,
    releasesUrl: `${repoUrl}/releases`,
    changelog:
      changelog.length > 0
        ? changelog
        : [
            {
              version,
              tag: `v${version}`,
              date: '2026-12-10',
              sections: [
                {
                  heading: 'Highlights',
                  items: [
                    'iOS-inspired Control Hub GUI with Dynamic Island FPS telemetry and Light/Dark themes',
                    'Borderless floating 3D Titanium iPhone Pro window at 60fps Retina with 90° rotation',
                    'Zero-WDA USB & Wi-Fi Auto Hot-Swap and 8-layer automated diagnostics',
                  ],
                },
              ],
            },
          ],
  };
}
