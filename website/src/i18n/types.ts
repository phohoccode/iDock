import type { NoteGroup, PackageId } from '@/lib/release-data';

export type Locale = 'en' | 'vi';

export interface TerminalOutputStep {
  delayMs: number;
  lines: string[];
  progress?: number;
}

export interface Dictionary {
  locale: Locale;
  htmlLang: string;
  meta: {
    title: string;
    description: string;
    ogTitle: string;
    ogDescription: string;
    keywords: string;
  };
  nav: {
    features: string;
    modes: string;
    useCases: string;
    gettingStarted: string;
    faq: string;
    download: string;
    downloadCta: string;
    githubAria: string;
    themeToggleAria: string;
    langSwitchLabel: string;
    langSwitchAria: string;
    menuAria: string;
    navAria: string;
  };
  hero: {
    badge: string;
    titleLine1: string;
    titleLine2: string;
    subtitle: string;
    primaryCta: string;
    secondaryCta: string;
    tertiaryCta: string;
    laptopCaption: string;
    simNotice: string;
    simResetBtn: string;
    stats: Array<{ value: string; label: string }>;
  };
  features: {
    eyebrow: string;
    title: string;
    subtitle: string;
    tryBtn: string;
    viewScreenBtn: string;
    items: Array<{
      preset?: 'display' | 'input' | 'audio' | 'handoff';
      galleryIndex?: number;
      num: string;
      eyebrow: string;
      title: string;
      body: string;
      benefitTag: string;
      scopeNote: string;
    }>;
    connectivity: {
      eyebrow: string;
      title: string;
      subtitle: string;
      compareLinkText: string;
      methods: Array<{
        id: 'usb' | 'wifi' | 'airplay';
        badge: string;
        title: string;
        bestFor: string;
        capabilities: string;
        requirement: string;
      }>;
    };
  };
  useCases: {
    eyebrow: string;
    title: string;
    subtitle: string;
    items: Array<{
      num: string;
      category: string;
      title: string;
      problem: string;
      solution: string;
      note?: string;
    }>;
  };
  performance: {
    eyebrow: string;
    title: string;
    subtitle: string;
    kpis: Array<{
      value: string;
      counterTarget?: string;
      counterPrefix?: string;
      unit: string;
      label: string;
      detail: string;
    }>;
    trustEyebrow: string;
    pillars: Array<{
      badge: string;
      title: string;
      description: string;
    }>;
    detailsToggle: string;
    detailsSubtitle: string;
    pipelineTitle: string;
    pipelineSteps: Array<{
      stage: string;
      tech: string;
      detail: string;
    }>;
    tableTitle: string;
    tableSubtitle: string;
    tableHeaders: [string, string, string, string, string];
    tableRows: Array<{
      scenario: string;
      dxvaP95: string;
      drops: string;
      resources: string;
      audioSync: string;
    }>;
    methodologyNote: string;
    limitationsNote: string;
    methodologyLinkText: string;
    architectureLinkText: string;
  };
  modes: {
    label: string;
    eyebrow: string;
    title: string;
    subtitle: string;
    tabs: {
      gui: {
        label: string;
      };
      cli: {
        label: string;
        headline: string;
        description: string;
        sourceBuildLink: string;
        previewLabel: string;
        runningLabel: string;
        progressLabel: string;
        copyBtn: string;
        copiedBtn: string;
        commands: Array<{
          id: string;
          command: string;
          summary: string;
          output: TerminalOutputStep[];
        }>;
      };
    };
  };
  gettingStarted: {
    eyebrow: string;
    title: string;
    subtitle: string;
    requirementsTitle: string;
    compatibilityNote: string;
    shortcutsTitle: string;
    shortcuts: Array<{ keys: string; action: string }>;
  };
  faq: {
    eyebrow: string;
    title: string;
    subtitle: string;
    docsLinkText: string;
    items: Array<{ q: string; a: string }>;
  };
  download: {
    eyebrow: string;
    title: string;
    subtitle: string;
    versionMetaLabel: string;
    osArchLabel: string;
    detectedOsWindows: string;
    detectedOsOther: string;
    mobileShareBtn: string;
    mobileCopiedBtn: string;
    recommendedTag: string;
    downloadBtn: string;
    allReleasesBtn: string;
    advancedToggle: string;
    checksumTitle: string;
    checksumSub: string;
    smartScreenNote: string;
    copyChecksumBtn: string;
    copiedBtn: string;
    changelogTitle: string;
    viewFullChangelog: string;
    changelogModalTitle: string;
    closeBtn: string;
    loading: string;
    noRelease: string;
    unavailable: string;
    assetMissing: string;
    githubBtn: string;
    checksumMissing: string;
    checksumConflict: string;
    notesEmpty: string;
    noteGroups: Record<NoteGroup, string>;
    packages: DownloadPackage[];
    arm64Package: DownloadPackage;
  };
  footer: {
    finalCta: {
      eyebrow: string;
      title: string;
      subtitle: string;
      primaryBtn: string;
      secondaryBtn: string;
    };
    tagline: string;
    privacyNote: string;
    productCol: string;
    resourcesCol: string;
    communityCol: string;
    links: {
      features: string;
      performance: string;
      modes: string;
      useCases: string;
      gettingStarted: string;
      faq: string;
      download: string;
      readme: string;
      compatibility: string;
      architectureDoc: string;
      changelog: string;
      github: string;
      issues: string;
      releases: string;
    };
    copyright: string;
  };
  pwa: {
    updateReady: string;
    reloadBtn: string;
    dismissAria: string;
    installWebApp: string;
  };
}

interface DownloadPackage {
  id: PackageId;
  title: string;
  subtitle: string;
  recommended?: boolean;
  bullets: string[];
}
