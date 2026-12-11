export type Locale = 'en' | 'vi';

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
    showcase: string;
    performance: string;
    modes: string;
    gettingStarted: string;
    download: string;
    downloadCta: string;
    githubAria: string;
    themeToggleAria: string;
    langSwitchLabel: string;
    langSwitchAria: string;
    menuAria: string;
  };
  hero: {
    badge: string;
    titleLine1: string;
    titleLine2: string;
    subtitle: string;
    primaryCta: string;
    secondaryCta: string;
    tertiaryCta: string;
    controlHubCaption: string;
    iphoneCaption: string;
    iphoneScreenBadge: string;
    iphoneMetrics: Array<{ label: string; value: string }>;
    stats: Array<{ value: string; label: string }>;
  };
  showcase: {
    eyebrow: string;
    title: string;
    subtitle: string;
    chapters: Array<{
      num: string;
      eyebrow: string;
      title: string;
      body: string;
      benefitTag: string;
    }>;
    modes: {
      usb: { label: string; badge: string; detail: string };
      wifi: { label: string; badge: string; detail: string };
      airplay: { label: string; badge: string; detail: string };
    };
    controls: {
      hotSwapBtn: string;
      hotSwapping: string;
      rotateBtn: string;
      homeBtn: string;
      lockBtn: string;
      screenshotBtn: string;
      mute: string;
      unmute: string;
      volumeLabel: string;
    };
    device: {
      name: string;
      statusHotSwapping: string;
      initialEvent: string;
      controlHintEvent: string;
      audioHintEvent: string;
      tapEvent: string;
      swipeEvent: string;
      rotateEvent: string;
      usbSwitchEvent: string;
      wifiSwitchEvent: string;
      airplaySwitchEvent: string;
      volumeUpEvent: string;
      volumeDownEvent: string;
      silentEvent: string;
      powerEvent: string;
      homeEvent: string;
      screenshotEvent: string;
      viewOnlyBlocked: string;
      screenLockedTitle: string;
      screenLockedSub: string;
      appTitle: string;
      appSubtitle: string;
    };
  };
  performance: {
    eyebrow: string;
    title: string;
    subtitle: string;
    kpis: Array<{
      value: string;
      unit: string;
      label: string;
      detail: string;
    }>;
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
    methodologyLinkText: string;
    architectureLinkText: string;
  };
  modes: {
    eyebrow: string;
    title: string;
    subtitle: string;
    tabs: {
      gui: {
        label: string;
        headline: string;
        description: string;
        capturesTitle: string;
        captures: Array<{
          id: string;
          title: string;
          caption: string;
          image: string;
        }>;
      };
      cli: {
        label: string;
        headline: string;
        description: string;
        promptHint: string;
        copyBtn: string;
        copiedBtn: string;
        commands: Array<{
          id: string;
          command: string;
          summary: string;
          output: string[];
        }>;
      };
    };
  };
  gettingStarted: {
    eyebrow: string;
    title: string;
    subtitle: string;
    requirementsTitle: string;
    requirements: Array<{
      title: string;
      detail: string;
      badge: string;
    }>;
    pathsTitle: string;
    paths: Array<{
      id: string;
      badge: string;
      title: string;
      subtitle: string;
      steps: Array<{ title: string; detail: string }>;
    }>;
    compatBtn: string;
    compatModalTitle: string;
    compatModalSub: string;
    compatClose: string;
    compatColumns: [string, string, string, string, string];
    compatRows: Array<[string, string, string, string, string]>;
    compatFootnote: string;
    shortcutsTitle: string;
    shortcuts: Array<{ keys: string; action: string }>;
  };
  download: {
    eyebrow: string;
    title: string;
    subtitle: string;
    latestBadge: string;
    liveSynced: string;
    fallbackNotice: string;
    offlineNotice: string;
    detectedOsWindows: string;
    detectedOsOther: string;
    recommendedTag: string;
    downloadBtn: string;
    allReleasesBtn: string;
    advancedToggle: string;
    checksumTitle: string;
    checksumSub: string;
    copyChecksumBtn: string;
    copiedBtn: string;
    changelogTitle: string;
    viewFullChangelog: string;
    changelogModalTitle: string;
    closeBtn: string;
    packages: Array<{
      id: 'installer' | 'portable' | 'exe';
      title: string;
      subtitle: string;
      recommended?: boolean;
      matchPattern: string;
      fallbackFile: string;
      bullets: string[];
    }>;
  };
  footer: {
    tagline: string;
    privacyNote: string;
    productCol: string;
    resourcesCol: string;
    communityCol: string;
    links: {
      showcase: string;
      performance: string;
      modes: string;
      gettingStarted: string;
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
