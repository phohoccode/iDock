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
    features: string;
    performance: string;
    modes: string;
    gettingStarted: string;
    download: string;
    community: string;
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
    metaLine: string;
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
    hint: string;
    techToggleLabel: string;
    chapters: Array<{
      num: string;
      eyebrow: string;
      title: string;
      body: string;
      benefitTag: string;
      techNote: string;
    }>;
    modes: {
      usb: { label: string; badge: string; detail: string };
      wifi: { label: string; badge: string; detail: string };
      airplay: { label: string; badge: string; detail: string };
    };
    controls: {
      sectionTitle: string;
      hotSwapBtn: string;
      hotSwapping: string;
      rotateBtn: string;
      pinBtn: string;
      homeBtn: string;
      switcherBtn: string;
      lockBtn: string;
      screenshotBtn: string;
      audioTitle: string;
      audioOn: string;
      audioOff: string;
      mute: string;
      unmute: string;
      volumeLabel: string;
      outputDevice: string;
      profileLabel: string;
      interactTip: string;
      sideButtonsTip: string;
    };
    device: {
      name: string;
      model: string;
      statusConnected: string;
      statusViewOnly: string;
      statusHotSwapping: string;
      eventLogLabel: string;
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
      switcherEvent: string;
      screenshotEvent: string;
      viewOnlyBlocked: string;
      screenLockedTitle: string;
      screenLockedSub: string;
      appTitle: string;
      appSubtitle: string;
    };
  };
  features: {
    eyebrow: string;
    title: string;
    subtitle: string;
    techToggleLabel: string;
    items: Array<{
      id: string;
      tag: string;
      title: string;
      description: string;
      highlights: string[];
      metric: string;
      metricLabel: string;
      techSummary: string;
    }>;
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
  };
  architecture: {
    eyebrow: string;
    title: string;
    subtitle: string;
    pillars: Array<{
      badge: string;
      title: string;
      description: string;
    }>;
    developerToggle: string;
    workspaceTitle: string;
    workspaceSubtitle: string;
    crates: Array<{
      name: string;
      layer: string;
      role: string;
    }>;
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
          badge: string;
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
      tui: {
        label: string;
        headline: string;
        description: string;
        statusBar: string;
        keyHints: string;
        tabs: [string, string, string];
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
  community: {
    eyebrow: string;
    title: string;
    subtitle: string;
    cards: Array<{
      title: string;
      description: string;
      cta: string;
      href: string;
      meta: string;
    }>;
    licenseNote: string;
  };
  footer: {
    tagline: string;
    productCol: string;
    resourcesCol: string;
    communityCol: string;
    links: {
      features: string;
      performance: string;
      architecture: string;
      download: string;
      readme: string;
      compatibility: string;
      architectureDoc: string;
      changelog: string;
      github: string;
      issues: string;
      discussions: string;
      releases: string;
    };
    copyright: string;
    builtWith: string;
  };
}
