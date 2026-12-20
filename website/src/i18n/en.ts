import type { Dictionary } from './types';

export const en: Dictionary = {
  locale: 'en',
  htmlLang: 'en',
  meta: {
    title: 'iDock — Use Your iPhone Right on Windows',
    description:
      'View your iPhone on Windows, use a mouse and keyboard, listen to audio and save original photos. Download iDock for free.',
    ogTitle: 'iDock — Control Your iPhone Right on Windows',
    ogDescription:
      'Control your iPhone, listen on your computer and move files over USB or Wi-Fi.',
    keywords:
      'iDock, control iPhone on Windows, mirror iPhone screen to PC, transfer iPhone photos to Windows, drag drop iPhone files, iPhone audio on PC, AirPlay Windows, USB Wi-Fi',
  },
  nav: {
    features: 'Features',
    modes: 'App preview',
    gettingStarted: 'Get started',
    faq: 'FAQ',
    download: 'Download',
    downloadCta: 'Download',
    githubAria: 'Open iDock GitHub repository',
    themeToggleAria: 'Switch between light and dark mode',
    langSwitchLabel: 'VI',
    langSwitchAria: 'Switch to Vietnamese',
    menuAria: 'Toggle navigation menu',
    navAria: 'Primary Navigation',
  },
  hero: {
    badge: 'Free · Open source · 64-bit Windows 10 and 11',
    titleLine1: 'Control your iPhone',
    titleLine2: 'right on Windows.',
    subtitle:
      'Use your mouse and keyboard, listen to iPhone audio and move photos and files between your iPhone and computer.',
    primaryCta: 'Download for Windows',
    secondaryCta: 'Try it here',
    laptopCaption: 'The control panel and iPhone window on Windows',
    simNotice: 'This demo uses sample data. No iPhone needed.',
    simResetBtn: 'Reset',
    stats: [
      { value: 'Display', label: 'Smooth viewing on a larger screen' },
      { value: 'PC audio', label: 'Listen on your computer' },
      { value: 'Photos and files', label: 'Keep original photo quality' },
      { value: 'Privacy', label: 'Direct connection' },
    ],
  },
  features: {
    eyebrow: 'Features',
    title: 'What can you do with iDock?',
    subtitle: 'Choose Try it to see how each feature works with sample data.',
    tryBtn: 'Try it',
    viewScreenBtn: 'See real capture',
    items: [
      {
        icon: 'mirror',
        preset: 'display',
        num: '01',
        title: 'View your iPhone screen',
        body: 'Rotate the screen to watch a video in landscape or read messages in portrait.',
        scopeNote: 'Watch over USB, Wi-Fi or AirPlay',
      },
      {
        icon: 'control',
        preset: 'input',
        num: '02',
        title: 'Use your mouse and keyboard',
        body: 'Click to open apps, type in Vietnamese and copy text between devices.',
        scopeNote: 'On iOS 17 or later, turn on Developer Mode',
      },
      {
        icon: 'audio',
        preset: 'audio',
        num: '03',
        title: 'Listen on your computer',
        body: 'Play music and videos through the speakers or headphones connected to your computer.',
        scopeNote: 'Works over USB, Wi-Fi and AirPlay',
      },
      {
        icon: 'photos',
        preset: 'photos',
        num: '04',
        title: 'Save photos and videos',
        body: 'Select multiple photos and videos and save the originals to your PC.',
        scopeNote: 'Save over USB without turning on Developer Mode',
      },
      {
        icon: 'files',
        preset: 'files',
        num: '05',
        title: 'Move files both ways',
        body: 'Drag documents into the iDock folder on your iPhone or copy them back to your computer.',
        scopeNote: 'Access is limited to the iDock folder and apps that support file sharing',
      },
      {
        icon: 'connect',
        preset: 'handoff',
        num: '06',
        title: 'Use a cable or Wi-Fi',
        body: 'After setup, unplug the cable to switch to Wi-Fi. Plug it back in to use USB.',
        scopeNote: 'Pair once by cable, then use the same Wi-Fi network',
      },
    ],
    connectivity: {
      eyebrow: '3 Ways to Connect',
      title: 'How would you like to connect?',
      compareLinkText: 'Compare your options',
      methods: [
        {
          id: 'usb',
          flowLabel: 'USB',
          badge: 'Wired',
          title: 'Use a USB cable',
          summary: 'Install Apple Devices so Windows recognises your iPhone when you plug it in.',
          requirement: 'You can copy photos and files over USB without Developer Mode.',
        },
        {
          id: 'wifi',
          flowLabel: 'Wi-Fi',
          badge: 'Wireless',
          title: 'Use Wi-Fi',
          summary: 'Pair once with a cable to control your iPhone and transfer files over Wi-Fi.',
          requirement: 'Use the same Wi-Fi network. To control an iPhone running iOS 17 or later, turn on Developer Mode.',
        },
        {
          id: 'airplay',
          flowLabel: 'AirPlay',
          badge: 'No cable',
          title: 'Watch and listen',
          summary: 'AirPlay is built into your iPhone. It sends your screen and audio to your computer over Wi-Fi.',
          requirement: 'Use the same Wi-Fi network. No Developer Mode needed. Mouse and keyboard control is unavailable.',
        },
      ],
    },
  },
  useCases: {
    eyebrow: 'Everyday Use Cases',
    title: 'Keep your iPhone within reach',
    subtitle: 'Reply to messages, save photos or show someone what to do from your computer.',
    items: [
      {
        icon: 'work',
        category: 'Work',
        title: 'Reply to messages',
        benefit: 'Use your computer keyboard to reply while you work.',
      },
      {
        icon: 'photos',
        category: 'Photos and documents',
        title: 'Add photos to a presentation',
        benefit: 'Choose photos from your iPhone and save the originals for your slides.',
      },
      {
        icon: 'present',
        category: 'Meetings and classes',
        title: 'Walk someone through a task',
        benefit: 'Show your iPhone screen so others can follow each step.',
      },
      {
        icon: 'media',
        category: 'Entertainment',
        title: 'Watch on a larger screen',
        benefit: 'Play a video on your iPhone and hear it through your computer speakers.',
        note: 'Some copyright-protected content may not be mirrorable.',
      },
      {
        icon: 'dev',
        category: 'Apps',
        title: 'Try an app',
        benefit: 'Open an app on your iPhone and try its controls with your mouse on Windows.',
      },
    ],
  },
  performance: {
    eyebrow: 'Using iDock',
    title: 'Picture, sound and privacy',
    subtitle: 'iDock adjusts video and audio as the connection between your iPhone and computer changes.',
    kpis: [
      {
        value: '60',
        counterTarget: '60',
        unit: 'FPS',
        label: 'Smooth visuals',
        detail: 'Natural motion and responsive control.',
      },
      {
        value: '0',
        counterTarget: '0',
        unit: 'dropped frames',
        label: 'Stable connection',
        detail: 'No dropped frames recorded during our 5-minute test.',
      },
      {
        value: '~158',
        counterTarget: '158',
        counterPrefix: '~',
        unit: 'MB RAM',
        label: 'Light on memory',
        detail: 'Runs gently alongside your everyday apps.',
      },
      {
        value: '1–3',
        unit: '% CPU',
        label: 'Low CPU usage',
        detail: 'Minimal impact on the rest of your work.',
      },
    ],
    conditionFootnote:
      'Measured on an iPhone 14 Pro and Windows 11 (Intel Core i5-11400H) in 5-minute runs. Real-world performance depends on your device and network.',
    trustEyebrow: 'What to know',
    pillars: [
      {
        icon: 'local',
        badge: 'Direct connection',
        title: 'Where does your data go?',
        description: 'iDock sends video, audio and files directly between your devices over a cable or your Wi-Fi network.',
      },
      {
        icon: 'open',
        badge: 'Open source',
        title: 'Free to use',
        description: 'You can use iDock without an account. Anyone can read its source code on GitHub.',
      },
      {
        icon: 'verified',
        badge: 'Test results',
        title: 'How will it run on my PC?',
        description: 'Smoothness depends on your iPhone, computer and connection. See how we tested it below.',
      },
    ],
    detailsToggle: 'See detailed test results',
    detailsSubtitle: 'See the devices, measurements and results from a five-minute test.',
    pipelineTitle: '4 steps from iPhone to Windows',
    pipelineSteps: [
      {
        stage: '1. Direct Link',
        tech: 'USB or local Wi-Fi',
        detail: 'Connects straight between your iPhone and PC without intermediate servers.',
      },
      {
        stage: '2. Video Processing',
        tech: 'Windows graphics support',
        detail: 'Uses built-in PC graphics where supported to keep visuals sharp and CPU light.',
      },
      {
        stage: '3. Adaptive Tuning',
        tech: 'Adjusts to connection',
        detail: 'Balances smoothness automatically and helps keep Wi-Fi sessions steady.',
      },
      {
        stage: '4. Synced Audio',
        tech: 'Built-in playback',
        detail: 'Plays directly on PC speakers and follows automatically when switching headsets.',
      },
    ],
    tableTitle: 'Test Run Summary (iPhone 14 Pro · Windows 11)',
    tableSubtitle: 'Reference PC: Intel Core i5-11400H, integrated Intel UHD graphics.',
    tableHeaders: ['Test Mode', 'Visuals', 'Stability', 'PC Resources', 'Audio'],
    tableRows: [
      {
        scenario: 'USB · High quality (5 min)',
        dxvaP95: 'Smooth, crisp text',
        drops: '0 dropped frames',
        resources: 'Low CPU · ~158 MB RAM',
        audioSync: 'Steady, zero dropouts',
      },
      {
        scenario: 'Stable local Wi-Fi (5 min)',
        dxvaP95: 'Smooth, crisp text',
        drops: '0 dropped frames',
        resources: 'Low CPU · Steady memory',
        audioSync: 'Steady, zero dropouts',
      },
      {
        scenario: 'Live 60 FPS window (USB)',
        dxvaP95: 'Reaches 60 FPS',
        drops: '0 dropped frames',
        resources: 'Around 1–3% CPU',
        audioSync: 'Synced video and audio',
      },
      {
        scenario: 'AirPlay View-Only (Wi-Fi)',
        dxvaP95: 'Live screen mirroring',
        drops: 'Runs reliably',
        resources: 'No extra background apps',
        audioSync: 'Plays through PC speakers',
      },
    ],
    methodologyNote:
      'Each test ran for up to 5 minutes on one computer with a stable local network. We have yet to test sessions lasting several hours.',
    limitationsNote:
      'Actual performance varies by iPhone model, USB cable, PC hardware, and Wi-Fi quality.',
    methodologyLinkText: 'View detailed test report',
    architectureLinkText: 'How iDock works',
  },
  modes: {
    label: 'Real iDock App Views',
    eyebrow: 'On Windows',
    title: 'Preview iDock',
    subtitle: 'Choose a screen to see the controls and what they do.',
    tabs: {
      gui: { label: 'Desktop App' },
      cli: {
        label: 'PowerShell',
        headline: 'Run iDock commands',
        description: 'PowerShell runs commands on Windows. To try these on your computer, enable the iDock command during installation.',
        sourceBuildLink: 'Build iDock from source',
        previewLabel: 'Sample results',
        runningLabel: 'Simulating…',
        progressLabel: 'Simulated check',
        copyBtn: 'Copy',
        copiedBtn: 'Copied',
        commands: [
          {
            id: 'version',
            command: 'idock --version | Out-Host',
            summary: 'Check your installed iDock version',
            output: [{ delayMs: 0, lines: ['idock {version}'] }],
          },
          {
            id: 'doctor',
            command: 'idock doctor',
            summary: 'Find connection problems and see how to fix them',
            output: [
              { delayMs: 0, lines: ['iDock PC Readiness Check (Windows)'] },
              { delayMs: 95, lines: ['[PASS] Apple Devices service on Windows'] },
              { delayMs: 110, lines: ['[WARN] USB check: no iPhone plugged in yet'] },
              { delayMs: 110, lines: ['[PASS] Local Wi-Fi network ready'] },
              { delayMs: 130, lines: ['[WARN] Windows Firewall: allow local Wi-Fi discovery'] },
              { delayMs: 145, lines: ['[PASS] Windows video & audio ready'] },
              { delayMs: 120, lines: ['', 'Summary: Your PC is ready to connect an iPhone.'] },
            ],
          },
          {
            id: 'wifi-pair',
            command: 'idock wifi-pair',
            summary: 'Pair over USB so you can use Wi-Fi later',
            output: [
              { delayMs: 0, lines: ['[INFO] Looking for your iPhone over USB…'] },
              { delayMs: 280, lines: ['[OK]   iPhone detected via USB', '[INFO] Setting up wireless Wi-Fi pairing…'] },
              { delayMs: 420, lines: ['[INFO] Unlock your iPhone and tap Allow if asked.'] },
              { delayMs: 380, lines: ['[OK]   Wi-Fi pairing ready!'] },
              { delayMs: 280, lines: ['You can now unplug USB and connect anytime with:', '  idock connect --wifi'] },
            ],
          },
          {
            id: 'connect',
            command: 'idock connect --wifi',
            summary: 'Connect to your paired iPhone over Wi-Fi',
            output: [
              { delayMs: 0, lines: ['[INFO] Looking for your paired iPhone on Wi-Fi…'] },
              { delayMs: 360, lines: ['[OK]   iPhone found', '[INFO] Starting screen, control, and PC audio…'] },
              { delayMs: 300, lines: ['[OK]   Connected over Wi-Fi!', '[INFO] iPhone window ready (press Ctrl+Shift+F for live speed).'] },
              { delayMs: 450, lines: ['[INFO] Mirror window closed.'] },
            ],
          },
          {
            id: 'probe',
            command: 'idock probe-stream --seconds 10 --prod-audio',
            summary: 'Check picture and sound over USB for 10 seconds',
            output: [
              { delayMs: 0, lines: ['[INFO] Connecting to iPhone over USB…'] },
              { delayMs: 280, lines: ['[INFO] Checking smoothness and PC audio for 10 seconds…'], progress: 25 },
              { delayMs: 395, lines: [], progress: 70 },
              { delayMs: 330, lines: [], progress: 100 },
              { delayMs: 230, lines: ['Sample Check Summary (10s, USB):', '  Smoothness   : 60 fps', '  Frame Drops  : 0', '  PC Audio     : Steady, zero cuts'] },
              { delayMs: 190, lines: ['[INFO] Plug in your iPhone and run this command to test your own PC.'] },
            ],
          },
          {
            id: 'demo',
            command: 'idock demo',
            summary: 'Try iDock without an iPhone',
            output: [
              { delayMs: 0, lines: ['[INFO] Opening iDock preview mode…'] },
              { delayMs: 320, lines: ['[OK]   Simulated iPhone window opened.'] },
              { delayMs: 410, lines: ['[INFO] Preview window closed.'] },
            ],
          },
        ],
      },
    },
  },
  gettingStarted: {
    eyebrow: 'Getting started',
    title: 'Set up iDock',
    subtitle: 'Check your devices, then choose how to connect.',
    requirementsTitle: 'Will iDock work with my devices?',
    setupTabsLabel: 'Choose how to connect',
    shortcutsToggle: 'See shortcuts and mouse controls',
    shortcuts: [
      { keys: 'Click or drag', action: 'Tap or swipe' },
      { keys: 'Ctrl + Scroll', action: 'Pinch zoom' },
      { keys: 'Right-click', action: 'Go back' },
      { keys: 'Ctrl + Shift + R', action: 'Rotate 90°' },
      { keys: 'Ctrl + Shift + T', action: 'Pin on top' },
      { keys: 'Ctrl + Shift + S', action: 'Screenshot' },
      { keys: 'Ctrl + Shift + H', action: 'Home button' },
      { keys: 'Ctrl + Shift + F', action: 'Show connection details' },
      { keys: 'Drag & Drop', action: 'Send to iDock folder' },
    ],
  },
  faq: {
    eyebrow: 'Help',
    title: 'Frequently asked questions',
    subtitle: 'Choose a question to see the answer.',
    docsLinkText: 'More help',
    items: [
      {
        q: 'Is iDock free?',
        a: 'Yes. You can use iDock without paying or creating an account.'
      },
      {
        q: 'Do I need to install anything on my iPhone?',
        a: 'On iOS 17 or later, no extra app is needed. Control on iOS 15 or 16 requires a companion app.'
      },
      {
        q: 'When do I need Developer Mode?',
        a: 'On iOS 17 or later, this setting lets you use a mouse and keyboard. AirPlay and USB file transfers work without it.'
      },
      {
        q: 'Can I use iDock without a cable?',
        a: 'For wireless control, pair with a cable first. To watch and listen, use AirPlay directly from your iPhone.'
      },
      {
        q: 'How do I type in Vietnamese?',
        a: 'In Settings, choose your preferred Vietnamese typing method, Telex or VNI. Then type on your computer keyboard.'
      },
      {
        q: 'How do I change the app language?',
        a: 'Open Settings and choose English or Tiếng Việt under Language. Select Auto to follow Windows.'
      },
      {
        q: 'Will saving photos reduce their quality?',
        a: 'iDock saves the original photos and videos you select from your iPhone library.'
      },
      {
        q: 'Can I send documents to my iPhone?',
        a: 'Drag documents into the iDock folder or a supported app. On your iPhone, open Files and choose On My iPhone, then iDock.'
      },
      {
        q: 'Why does my computer not see my iPhone over USB?',
        a: 'Install Apple Devices so Windows can recognise your iPhone. Use a data cable, unlock your iPhone and tap Trust for your own computer.'
      },
      {
        q: 'Why can’t I find my iPhone over Wi-Fi?',
        a: 'Check that both devices use the same Wi-Fi network. If you haven’t paired them yet, connect the cable and set up Wi-Fi in iDock.'
      },
      {
        q: 'Why is the screen black after connecting?',
        a: 'Open Checks in iDock. If Windows needs a video extension, see the help under Compare options.'
      },
      {
        q: 'Why can’t I hear anything?',
        a: 'Turn on iPhone audio in iDock and check the volume. In Settings, select the speakers or headphones you are using.'
      },
      {
        q: 'Why can I see the screen but not click anything?',
        a: 'AirPlay only supports watching and listening. Choose control over USB or Wi-Fi and check Developer Mode.'
      },
      {
        q: 'Does my data go through another server?',
        a: 'iDock sends your screen, sound and files directly between your iPhone and computer over USB or Wi-Fi.'
      },
      {
        q: 'What should I do if Windows shows a warning?',
        a: 'Windows SmartScreen warns you about unfamiliar apps. Only download from the official iDock page on GitHub and stop if you are unsure.'
      }
    ],
  },
  download: {
    eyebrow: 'Free download',
    title: 'Download iDock for Windows',
    subtitle: 'If this is your first time using iDock, choose the installer.',
    detectedOsOther: 'You need a computer running 64-bit Windows 10 or 11 (x64). Send this link to your computer to download iDock.',
    mobileShareBtn: 'Send link to computer',
    mobileCopiedBtn: 'Link copied',
    recommendedTag: 'Recommended',
    downloadBtn: 'Download',
    allReleasesBtn: 'View other versions',
    advancedToggle: 'Release notes and file checks',
    checksumTitle: 'Check your download',
    checksumSub: 'SHA-256 helps you check a file. Open PowerShell in your downloads folder, run the command below and compare the two codes.',
    smartScreenNote: 'If the codes differ, do not open the file. Download it again from the official iDock page on GitHub.',
    copyChecksumBtn: 'Copy command',
    copiedBtn: 'Copied',
    changelogTitle: 'What’s new',
    viewFullChangelog: 'Read full notes',
    changelogModalTitle: 'iDock Release Notes',
    closeBtn: 'Close',
    loading: 'Checking latest release…',
    noRelease: 'No public stable release yet.',
    unavailable: 'We could not check for updates. You can still find downloads on GitHub.',
    assetMissing: 'Package temporarily unavailable',
    githubBtn: 'View downloads on GitHub',
    checksumMissing: 'No SHA-256 hash available yet.',
    checksumConflict: 'The verification codes do not match. Do not open this file.',
    notesEmpty: 'See full release notes on GitHub.',
    noteGroups: {
      features: 'New features',
      improvements: 'Improvements',
      fixes: 'Bug fixes',
      performance: 'Performance & UX',
      important: 'Important',
    },
    arm64Package: {
      id: 'arm64',
      title: 'Windows ARM64',
      subtitle: 'Surface / Snapdragon',
      bullets: ['See setup instructions inside release notes.'],
    },
    packages: [
      {
        id: 'installer',
        title: 'Installer',
        subtitle: 'Best for most people',
        recommended: true,
        bullets: [
          'Open the downloaded file and follow the steps.',
          'Open iDock from the Windows Start menu after installation.',
        ],
      },
      {
        id: 'portable',
        title: 'Portable folder',
        subtitle: 'Extract the folder and open the app',
        bullets: [
          'Right-click the downloaded file and choose Extract All.',
          'Open the extracted folder and run idock.exe.',
        ],
      },
      {
        id: 'exe',
        title: 'Single file',
        subtitle: 'Download and open directly',
        bullets: [
          'Open the iDock file you downloaded.',
          'No installation or extraction needed.',
        ],
      },
    ],
  },
  footer: {
    tagline: 'Control your iPhone and transfer files on Windows.',
    privacyNote: 'iDock connects directly to your iPhone. This site does not use tracking cookies.',
    productCol: 'Product',
    resourcesCol: 'Docs',
    communityCol: 'Open Source',
    links: {
      features: 'Features',
      performance: 'Performance and privacy',
      modes: 'App Views',
      useCases: 'Use Cases',
      gettingStarted: 'Get started',
      faq: 'FAQ',
      download: 'Download',
      readme: 'User guide',
      compatibility: 'Supported devices',
      architectureDoc: 'How iDock works',
      changelog: 'What’s New',
      github: 'GitHub',
      issues: 'Report a problem',
      releases: 'All releases',
    },
    copyright: '© 2026 phohoccode · Open source (MIT / Apache-2.0), not affiliated with Apple Inc. or Microsoft Corp.',
  },
  pwa: {
    updateReady: 'A website update is ready',
    reloadBtn: 'Reload',
    dismissAria: 'Dismiss update notice',
    installWebApp: 'Add this site to your home screen',
  },
};
