import type { Dictionary } from './types';

export const en: Dictionary = {
  locale: 'en',
  htmlLang: 'en',
  meta: {
    title: 'iDock — Use Your iPhone Right on Windows',
    description:
      'Free open-source Windows app to mirror and control your iPhone with mouse & keyboard, hear PC audio, and transfer original photos & files over USB or Wi-Fi.',
    ogTitle: 'iDock — Your iPhone. Right on Windows.',
    ogDescription:
      'Mirror your iPhone screen, control it with mouse and keyboard, hear audio on PC speakers, export original photos, and exchange files both ways over USB or Wi-Fi. Free, open source, and local-only.',
    keywords:
      'iDock, control iPhone on Windows, mirror iPhone screen to PC, transfer iPhone photos to Windows, drag drop iPhone files, iPhone audio on PC, AirPlay Windows, USB Wi-Fi',
  },
  nav: {
    features: 'Features',
    modes: 'App Views',
    useCases: 'Use Cases',
    gettingStarted: 'Setup',
    faq: 'FAQ',
    download: 'Download',
    downloadCta: 'Download',
    githubAria: 'Open iDock GitHub repository',
    themeToggleAria: 'Toggle light and dark theme',
    langSwitchLabel: 'VI',
    langSwitchAria: 'Switch language to Vietnamese',
    menuAria: 'Toggle navigation menu',
    navAria: 'Primary Navigation',
  },
  hero: {
    badge: 'Free · Open Source · Windows 10 & 11 (64-bit)',
    titleLine1: 'Your iPhone.',
    titleLine2: 'Right on Windows.',
    subtitle:
      'Mirror your screen in sharp clarity, control your iPhone with mouse and keyboard, hear sound on PC speakers, save original photos, and exchange files both ways — over USB or Wi-Fi, no jailbreak required.',
    primaryCta: 'Download iDock for Windows',
    secondaryCta: 'See iDock in action',
    tertiaryCta: 'Source on GitHub',
    laptopCaption: 'iDock Control Hub and floating iPhone window running side by side on Windows',
    simNotice: 'Interactive simulation — does not connect to or access your real iPhone',
    simResetBtn: 'Reset demo',
    stats: [
      { value: '60 FPS', label: 'Smooth mirroring & 90° rotate' },
      { value: 'PC Audio', label: 'Built-in sound on Windows speakers' },
      { value: 'Photos & Files', label: 'Original export & iDock folder' },
      { value: '100% Local', label: 'Open source, no jailbreak needed' },
    ],
  },
  features: {
    eyebrow: 'What can you do with iDock?',
    title: 'Everything you need from your iPhone, right on Windows.',
    subtitle:
      'From instant AirPlay viewing to full mouse-and-keyboard control, built-in PC audio, original photo export, and two-way file transfer — with clear support per mode.',
    tryBtn: 'Try in simulation',
    viewScreenBtn: 'See real capture',
    items: [
      {
        preset: 'display',
        num: '01',
        eyebrow: 'Screen Mirroring',
        title: 'Everything on your iPhone, right in front of you',
        body: 'View your iPhone screen with sharp text, deep blacks, true device proportions, 90° landscape rotation, and always-on-top pinning. Adapts live to network conditions to keep motion steady.',
        benefitTag: 'Crisp Clarity · 90° Rotate · Pin on Top',
        scopeNote: 'Works over USB, Wi-Fi & AirPlay (View-Only)',
      },
      {
        preset: 'input',
        num: '02',
        eyebrow: 'Control & Natural Typing',
        title: 'Control your iPhone without leaving your keyboard',
        body: 'Click, drag, scroll, pinch-to-zoom, and press side hardware buttons from Windows. Includes natural Vietnamese typing (VNI/Telex, compatible with UniKey/EVKey/Windows IME) and two-way text Ctrl+C/V copy-paste.',
        benefitTag: 'Mouse & Keyboard · VNI/Telex · Ctrl+C/V',
        scopeNote: 'Full Control mode (iOS 17+ & Developer Mode required)',
      },
      {
        preset: 'audio',
        num: '03',
        eyebrow: 'Built-In PC Audio',
        title: 'Don’t just see it. Hear it on your PC too.',
        body: 'Listen to iPhone audio straight through your Windows speakers or headset with no extra audio add-ons required. Full Control automatically lowers your iPhone speaker to prevent echo and resumes if you switch headsets.',
        benefitTag: 'Built-In Decoder · Auto-Lower Phone',
        scopeNote: 'Full Control & AirPlay (subject to Wi-Fi stability & DRM)',
      },
      {
        galleryIndex: 1,
        num: '04',
        eyebrow: 'Original Photos & Videos',
        title: 'Export uncompressed photos and videos to Windows',
        body: 'Browse your iPhone camera roll in a 4-column grid or list view, preview instantly, and click “Backup new photos” to export 100% original .HEIC, .JPG, .MOV, and .MP4 files — no chat-app compression.',
        benefitTag: '4-Column Grid · 100% Original Quality',
        scopeNote: 'Exports from iPhone photo library · USB works without Developer Mode',
      },
      {
        galleryIndex: 2,
        num: '05',
        eyebrow: 'Two-Way File Transfer',
        title: 'Drag and drop files between Windows and your iDock folder',
        body: 'Drop files or folders from Windows onto Control Hub or the floating iPhone window to open them right inside Apple’s Files app on iPhone, create subfolders, or pull files back to your PC over USB or Wi-Fi.',
        benefitTag: 'Two-Way Drag & Drop · iDock Folder',
        scopeNote: 'Scoped to the dedicated iDock folder & file-sharing app containers (not full iOS root)',
      },
      {
        preset: 'handoff',
        num: '06',
        eyebrow: 'USB & Wi-Fi Connectivity',
        title: 'Pick rock-solid USB or cable-free Wi-Fi',
        body: 'Plug in USB for peak clarity and fast photo backups, or pair once to go completely wireless. iDock transitions seamlessly between USB and Wi-Fi without closing your active window.',
        benefitTag: 'USB · Wi-Fi · Seamless Switching',
        scopeNote: 'Wi-Fi requires one-time USB pairing on the same local network',
      },
    ],
    connectivity: {
      eyebrow: 'Choose how to connect',
      title: 'USB, Wi-Fi, or AirPlay — which mode fits you best?',
      subtitle:
        'Each connection mode serves a clear purpose. You can switch between them anytime directly inside Control Hub.',
      compareLinkText: 'Compare all 4 modes in detail',
      methods: [
        {
          id: 'usb',
          badge: 'Most Stable · Fastest',
          title: 'Direct USB Cable',
          bestFor: 'Best for continuous work, sharpest display quality, and exporting large photo libraries.',
          capabilities: 'Screen mirroring + mouse/keyboard control + Vietnamese typing + clipboard + PC audio + two-way photos & files.',
          requirement: 'Requires free Apple Devices app. Developer Mode needed only for control — USB photo/file transfer works without it.',
        },
        {
          id: 'wifi',
          badge: 'Cable-Free Flexibility',
          title: 'Wi-Fi (Full Control)',
          bestFor: 'Best for a clean, wire-free desk after one quick USB pairing.',
          capabilities: 'Full mirroring, control, PC audio, photo export, and two-way file transfer; automatically transitions with USB.',
          requirement: 'Requires one-time USB pairing, same local Wi-Fi, and Developer Mode (iOS 17+). Smoothness depends on Wi-Fi signal.',
        },
        {
          id: 'airplay',
          badge: 'Ready in 10 Seconds',
          title: 'AirPlay — View Only',
          bestFor: 'Best for quick wireless screen sharing and audio without cables or phone settings.',
          capabilities: 'Screen mirroring + iPhone audio on Windows speakers directly from iPhone Control Center.',
          requirement: 'Same local Wi-Fi only (iOS 17+). No USB cable or Developer Mode needed; does not support mouse/keyboard control or file transfer.',
        },
      ],
    },
  },
  useCases: {
    eyebrow: 'Real-World Use Cases',
    title: 'Built for the workflows you actually do every day.',
    subtitle:
      'Keep your focus on Windows while your iPhone stays effortlessly within reach — whether you are working, backing up photos, or testing apps.',
    items: [
      {
        num: '01',
        category: 'Work & Study',
        title: 'Reply to messages and check OTPs beside your documents',
        problem: 'Constantly picking up your phone to read notifications, copy verification codes, or type long replies breaks your focus.',
        solution: 'Pin your iPhone window right beside Word, Excel, or your browser, type naturally from your PC keyboard, and copy-paste links/text both ways with Ctrl+C/V.',
      },
      {
        num: '02',
        category: 'Photos & File Management',
        title: 'Back up original photos and move documents without cloud limits',
        problem: 'Sending photos over chat apps crushes image quality, while cloud sync eats storage and slows down transfers.',
        solution: 'Open the Files tab to browse a 4-column photo grid, run incremental “Backup new photos” at 100% original resolution, or drop PDFs and folders into your iDock folder.',
      },
      {
        num: '03',
        category: 'App Demos & Tutorials',
        title: 'Present real iPhone apps clearly in meetings or tutorials',
        problem: 'Demonstrating a mobile app during a Windows video call or tutorial often suffers from blurry frames or awkward aspect ratios.',
        solution: 'Show a crisp, true-proportion iPhone window (with 90° rotation when needed) ready to share in meetings or capture with your favorite PC screen recorder.',
        note: 'iDock includes instant PNG screenshots (Ctrl+Shift+S); for video recording, capture the window with a PC recorder like OBS.',
      },
      {
        num: '04',
        category: 'Media & Entertainment',
        title: 'Watch clips and hear iPhone audio through your PC headset',
        problem: 'You want to watch a clip or listen to audio from an iPhone app without swapping headphones away from your PC.',
        solution: 'Use built-in PC audio in Full Control or AirPlay mode so sound plays through your Windows speakers or headset while Full Control lowers your phone speaker to stop echo.',
        note: 'DRM-protected streaming apps may restrict screen capture in accordance with iOS policy.',
      },
      {
        num: '05',
        category: 'iOS Testing & QA',
        title: 'Interact with a physical iPhone directly from Windows',
        problem: 'Testing real iOS behavior alongside Windows dev tools slows down QA when switching hands and diagnosing connection issues.',
        solution: 'Control real hardware with mouse and keyboard, inspect live FPS and latency via Ctrl+Shift+F, and run idock doctor --json for repeatable diagnostics.',
      },
    ],
  },
  performance: {
    eyebrow: 'Verified Performance & Privacy',
    title: 'Lightweight by design, backed by public test data and local-only privacy.',
    subtitle:
      'Every figure below comes directly from documented real-hardware runs (iPhone 14 Pro & Windows 11 Intel Core i5-11400H), clearly stating test conditions and what remains unmeasured.',
    kpis: [
      {
        value: '60',
        counterTarget: '60',
        unit: 'FPS',
        label: 'Steady 60 fps display',
        detail: '60 fps source/decode cadence during motion; 0.3–0.4 ms software present latency on a 144 Hz display',
      },
      {
        value: '0',
        counterTarget: '0',
        unit: 'drops',
        label: 'Zero drops in 5-min tests',
        detail: '0 video drops and 0 audio cuts across 5-minute continuous USB and clean-LAN Wi-Fi soak tests',
      },
      {
        value: '~158',
        counterTarget: '158',
        counterPrefix: '~',
        unit: 'MB RAM',
        label: 'Compact memory footprint',
        detail: 'Steady ~158 MB working set (USB) and ~142–157 MB (Wi-Fi) across 5-minute runs with no memory leak',
      },
      {
        value: '1–3',
        unit: '% CPU',
        label: 'Easy on your PC',
        detail: '0.24–1.13% CPU in 5-minute headless probes and ~2.2–2.6% CPU in the live 60 fps window on Intel Core i5-11400H',
      },
    ],
    trustEyebrow: 'Privacy, Security & Open Source',
    pillars: [
      {
        badge: '100% Local-Only',
        title: 'Direct device-to-PC link, zero cloud relays',
        description:
          'Screen frames, audio, inputs, and files travel strictly over USB or your local Wi-Fi network. The desktop app requires no account and sends zero telemetry.',
      },
      {
        badge: 'MIT / Apache-2.0 Open Source',
        title: 'Public source code & verifiable downloads',
        description:
          'Every line of code is inspectable on GitHub. Official releases ship with SHA-256 checksums, an artifact manifest, and a CycloneDX software bill of materials so you can verify downloads before running.',
      },
      {
        badge: 'Transparent Boundaries',
        title: 'Clear test conditions & honest limits',
        description:
          'Real-world performance depends on your PC hardware and Wi-Fi stability. All benchmarks link directly to the raw test report and openly note what is not yet measured (such as optical input-to-display latency).',
      },
    ],
    detailsToggle: 'Inspect details: how it works & full real-device test table',
    detailsSubtitle:
      'Summarized from verified Release-build runs (with embedded audio decoder) on iPhone 14 Pro and Windows 11 (Intel Core i5-11400H, measured 2026-12-13).',
    pipelineTitle: '4 steps iDock uses to bring your iPhone to Windows',
    pipelineSteps: [
      {
        stage: '1. Direct Local Link',
        tech: 'USB Cable or Same Wi-Fi',
        detail: 'Video, audio, and files move directly between your iPhone and PC on your local network — never through external servers.',
      },
      {
        stage: '2. Built-In Graphics Decode',
        tech: 'Uses Your PC’s Video Engine',
        detail: 'Leverages Windows hardware video decoding where supported so fine text stays crisp while CPU usage stays low.',
      },
      {
        stage: '3. Adaptive Live Tuning',
        tech: '60 fps · Deep True Blacks',
        detail: 'Automatically adjusts buffering for video, gaming, or typing and recovers proactively from Wi-Fi packet loss.',
      },
      {
        stage: '4. Synced Sound & Smart Resume',
        tech: 'Embedded Audio Decoder',
        detail: 'Plays sound through Windows speakers or headphones out of the box and resumes automatically when switching headsets.',
      },
    ],
    tableTitle: 'Verified Real-Device Test Results (iPhone 14 Pro · Windows 11 x64)',
    tableSubtitle:
      'Measured on the production-parity Release build (embedded audio decoder, 0 external FFmpeg child processes), Windows 11 Intel Core i5-11400H, Intel UHD Graphics.',
    tableHeaders: ['Test Run (5 min / 30 s)', 'Video & Decode Speed', 'Frame Drops', 'CPU & Memory', 'Audio'],
    tableRows: [
      {
        scenario: 'USB Cable · High-Clarity Video + Audio (5-min probe)',
        dxvaP95: '10,545 frames · 8.97 ms avg decode (95% ≤ 12.74 ms)',
        drops: '0 drops / 0 stalls',
        resources: '0.24–1.13% CPU · ~158 MB RAM (+0.9 MB)',
        audioSync: '0 cuts · 0.05 ms avg decode',
      },
      {
        scenario: 'Wireless Wi-Fi · Video + Audio on clean LAN (5-min probe)',
        dxvaP95: '10,664 frames · 8.38 ms avg decode (95% ≤ 9.87 ms)',
        drops: '0 drops / 0 stalls',
        resources: '0.26–1.07% CPU · Stable RAM (+0.7 MB)',
        audioSync: '0 cuts · 0.07 ms avg decode',
      },
      {
        scenario: 'Live 60 fps Desktop Window (USB, 144 Hz monitor, 30 s)',
        dxvaP95: '60.0 fps source · 0.3–0.4 ms present · 9.1 ms decode',
        drops: '0 drops',
        resources: '~2.6% CPU during live window render',
        audioSync: '0 cuts · +1.8 to +21.3 ms A/V offset',
      },
      {
        scenario: 'AirPlay View-Only on physical iPhone (Wi-Fi)',
        dxvaP95: 'Live H.264 video decode over Wi-Fi',
        drops: 'Functional pass',
        resources: '0 external audio processes',
        audioSync: 'Direct playback on Windows speakers',
      },
    ],
    methodologyNote:
      'Scope & limitations: Results above reflect one reference PC across 5-minute soak tests on a clean local network. Optical input-to-display latency and multi-hour endurance soaks have not been measured. Real-world results vary by GPU, window size, and Wi-Fi interference. Press Ctrl+Shift+F while connected to inspect live telemetry on your own PC.',
    limitationsNote:
      'Website privacy distinction: This static website sets no advertising or analytics tracking cookies; it only queries public GitHub Releases metadata to show the latest stable version.',
    methodologyLinkText: 'Read full benchmark report (GitHub)',
    architectureLinkText: 'View technical architecture (GitHub)',
  },
  modes: {
    label: 'Real iDock App Views',
    eyebrow: 'Real App Captures & CLI',
    title: 'See the actual Windows app before you download.',
    subtitle:
      'All 6 captures below are taken directly from the real iDock Windows app — or switch to Quick Commands if you enjoy launching from PowerShell.',
    tabs: {
      gui: { label: 'Desktop App' },
      cli: {
        label: 'Quick Commands',
        headline: 'Optional PowerShell commands',
        description:
          'Prefer working from the keyboard? Tick the CLI option during installation to run diagnostics, pair Wi-Fi, or connect straight from PowerShell.',
        sourceBuildLink: 'Build from source guide (GitHub)',
        previewLabel: 'Simulated Output',
        runningLabel: 'Running simulation…',
        progressLabel: 'Simulated check',
        copyBtn: 'Copy',
        copiedBtn: 'Copied',
        commands: [
          {
            id: 'version',
            command: 'idock --version | Out-Host',
            summary: 'Check which version of iDock is installed on your PC',
            output: [{ delayMs: 0, lines: ['idock {version}'] }],
          },
          {
            id: 'doctor',
            command: 'idock doctor',
            summary: 'Check if your PC is ready for iPhone and get quick fix suggestions',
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
            summary: 'Pair once over USB so you can connect wirelessly over Wi-Fi later',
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
            summary: 'Mirror, control, and hear your paired iPhone wirelessly over Wi-Fi',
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
            summary: 'Run a quick 10-second check of video smoothness and PC audio over USB',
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
            summary: 'Try the floating iPhone window before plugging in a real iPhone',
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
    eyebrow: 'Compatibility & Setup',
    title: 'Check your devices and get started in minutes.',
    subtitle:
      'See exactly what your Windows PC and iPhone need upfront — start AirPlay in 10 seconds, or follow 3 clear steps for full control and photo/file transfer.',
    requirementsTitle: 'System Requirements & Compatibility',
    compatibilityNote:
      'Good to know: Opening the desktop app works immediately on 64-bit Windows 10/11, while USB connections and mouse/keyboard control require Apple Devices and Developer Mode as listed below.',
    shortcutsTitle: 'Handy Shortcuts',
    shortcuts: [
      { keys: 'Click / Drag', action: 'Tap & swipe screen' },
      { keys: 'Ctrl + Scroll', action: 'Two-finger zoom' },
      { keys: 'Right Click', action: 'Go Back' },
      { keys: 'Ctrl + Shift + R', action: 'Rotate 90°' },
      { keys: 'Ctrl + Shift + T', action: 'Pin on top' },
      { keys: 'Ctrl + Shift + S', action: 'Save screenshot' },
      { keys: 'Ctrl + Shift + H', action: 'Home button' },
      { keys: 'Ctrl + Shift + F', action: 'Live stats overlay' },
      { keys: 'Drag & Drop files', action: 'Send to iDock folder' },
    ],
  },
  faq: {
    eyebrow: 'Frequently Asked Questions',
    title: 'Quick answers before you download.',
    subtitle:
      'Clear, honest answers on pricing, privacy, Developer Mode, file transfer scope, and Windows requirements.',
    docsLinkText: 'Read full documentation on GitHub',
    items: [
      {
        q: 'Is iDock really free and open source, without accounts?',
        a: 'Yes. iDock is free and dual-licensed under MIT and Apache-2.0, with zero ads, zero paywalls, and no account required.',
      },
      {
        q: 'Do I need to jailbreak my iPhone or install an App Store companion app?',
        a: 'No jailbreak is required. On iOS 17 and later (Full Control, AirPlay, and Photos/Files), you do not need to install any companion app on your iPhone. Only older iOS 15–16 devices need a companion runner in Compatibility Mode.',
      },
      {
        q: 'Why is Developer Mode needed, and when can I skip it?',
        a: 'Developer Mode is Apple’s built-in toggle in Settings → Privacy & Security that permits a trusted computer to send touch/keyboard control (no Apple Developer account required). If Apple hides the toggle, plug in USB and click “Reveal hidden toggle” in iDock. You do NOT need Developer Mode for AirPlay View-Only or USB Photo/File transfer.',
      },
      {
        q: 'How do USB, Wi-Fi, and AirPlay compare — which should I pick?',
        a: 'Use USB for peak image clarity, lowest hiccups, and fast bulk photo exports. Use Wi-Fi (after one USB pairing) for wireless full control and file transfers. Use AirPlay when you only want to view your screen and hear audio in 10 seconds with zero cable or setup.',
      },
      {
        q: 'Which modes support mouse, keyboard, Vietnamese typing, and copy-paste?',
        a: 'Full Control mode (iOS 17+) supports clicking, swiping, two-finger zoom, natural Vietnamese typing (VNI/Telex with UniKey, EVKey, or Windows IME), and two-way text Ctrl+C/V over both USB and Wi-Fi. AirPlay is view-only plus audio.',
      },
      {
        q: 'How does iPhone audio on PC speakers work?',
        a: 'Official GitHub release packages include a built-in audio decoder so iPhone sound plays through your Windows speakers or headphones in both Full Control and AirPlay modes. You can choose your output speaker in Settings; Full Control also lowers your phone speaker automatically to stop echo.',
      },
      {
        q: 'What folders and file types can Photo & File transfer access?',
        a: 'Following iOS security boundaries, iDock keeps two clear scopes: (1) Original photo/video export lets you browse your iPhone camera roll in a 4-column grid and export uncompressed .HEIC/.JPG/.MOV/.MP4 files to Windows; (2) Two-way file transfer works inside the dedicated iDock folder (viewable in Apple’s Files app) and supported file-sharing app containers — not the full iOS root filesystem.',
      },
      {
        q: 'Do I need to install Apple Devices or HEVC extensions on Windows?',
        a: 'For reliable USB detection and file transfer, install Apple’s free official Apple Devices app (or iTunes) from the Microsoft Store. Most Windows 11 PCs already decode HEVC video; if the mirror window appears black on Windows 10 or Windows N, install HEVC Video Extensions or Media Feature Pack from the Microsoft Store.',
      },
      {
        q: 'Are my screen, audio, or personal photos ever sent to external servers?',
        a: 'No. The iDock desktop app communicates strictly between your iPhone and your Windows PC over USB or your local Wi-Fi network, with no cloud relay and no telemetry. This website also uses no tracking or ad cookies.',
      },
      {
        q: 'Why does Windows show a blue “Windows protected your PC” (SmartScreen) prompt?',
        a: 'Because iDock is an independent free open-source project without a paid commercial code-signing certificate yet. Never disable Windows security globally — instead, verify you downloaded from the official GitHub Releases page (optionally verify the SHA-256 hash below), then click “More info” → “Run anyway”.',
      },
    ],
  },
  download: {
    eyebrow: 'Free Download',
    title: 'Download the latest stable release for Windows.',
    subtitle:
      'Free, open source, and no sign-up required. Version, file sizes, release notes, and SHA-256 checksums sync automatically from GitHub Releases.',
    versionMetaLabel: 'Latest stable',
    osArchLabel: 'Windows 10 & 11 · 64-bit (x64)',
    detectedOsWindows: 'You’re on Windows — grab the recommended installer below for the quickest setup.',
    detectedOsOther:
      'Viewing on a phone or non-Windows device — iDock is a desktop app for Windows 10 & 11 (64-bit). Copy or share this page link to open it on your Windows PC.',
    mobileShareBtn: 'Share / Copy link for your PC',
    mobileCopiedBtn: 'Link copied — open it on your Windows PC',
    recommendedTag: 'Recommended',
    downloadBtn: 'Download',
    allReleasesBtn: 'See all releases & manifests on GitHub',
    advancedToggle: 'Verify download (SHA-256) & SmartScreen note (optional)',
    checksumTitle: 'Verify file integrity (SHA-256)',
    checksumSub:
      'Optional: run this PowerShell command in your download folder and match the output against the official SHA-256 hash published on GitHub Releases:',
    smartScreenNote:
      'Safety tip: Always download from the official GitHub Releases page. If Windows SmartScreen prompts on first launch, choose More info → Run anyway — never disable system-wide protection.',
    copyChecksumBtn: 'Copy command',
    copiedBtn: 'Copied',
    changelogTitle: 'What’s new in this stable release',
    viewFullChangelog: 'Read full release notes',
    changelogModalTitle: 'iDock Release Notes',
    closeBtn: 'Close',
    loading: 'Checking latest stable release…',
    noRelease: 'No public stable release is published yet.',
    unavailable: 'Could not reach GitHub right now. You can still download directly from the official GitHub Releases page.',
    assetMissing: 'This package is temporarily unavailable',
    githubBtn: 'Open GitHub Releases',
    checksumMissing: 'No SHA-256 hash available for this file yet.',
    checksumConflict: 'Verification hashes did not match — hidden automatically for safety.',
    notesEmpty: 'No English summary is available for this release yet. View the original notes on GitHub.',
    noteGroups: {
      features: 'New features',
      improvements: 'Experience improvements',
      fixes: 'Bug fixes',
      performance: 'Performance & UX',
      important: 'Important notes',
    },
    arm64Package: {
      id: 'arm64',
      title: 'Windows on ARM',
      subtitle: 'For Surface & Snapdragon Windows PCs',
      bullets: ['See setup instructions inside the release notes.'],
    },
    packages: [
      {
        id: 'installer',
        title: 'Windows Installer',
        subtitle: 'Recommended · Standard setup (.exe)',
        recommended: true,
        bullets: [
          'Per-user setup (no admin password needed) with Start Menu shortcut',
          'Optional PowerShell CLI in PATH plus built-in PC audio decoder',
        ],
      },
      {
        id: 'portable',
        title: 'Portable Zip',
        subtitle: 'No installation required (.zip)',
        bullets: [
          'Extract anywhere and double-click idock.exe to run right away',
          'Self-contained and easy to keep in a personal folder or USB drive',
        ],
      },
      {
        id: 'exe',
        title: 'Single File App',
        subtitle: 'One standalone executable (.exe)',
        bullets: [
          'Download a single file and launch Control Hub with nothing to extract',
          'Includes full control, photo/file bridge, and built-in PC audio',
        ],
      },
    ],
  },
  footer: {
    finalCta: {
      eyebrow: 'Ready to try iDock?',
      title: 'Bring your iPhone closer to your Windows PC.',
      subtitle:
        'Download the free stable release for Windows 10 & 11 — mirror, control with mouse and keyboard, hear PC audio, and transfer photos & files locally.',
      primaryBtn: 'Download iDock for Windows',
      secondaryBtn: 'Check compatibility',
    },
    tagline:
      'Mirror, control with mouse and keyboard, hear PC audio, and transfer iPhone photos & files right on Windows — free, open source, and local-only.',
    privacyNote:
      'The desktop app runs 100% locally (no cloud relays, no telemetry). This website uses no tracking cookies and only fetches public GitHub Releases metadata.',
    productCol: 'Product',
    resourcesCol: 'Documentation',
    communityCol: 'Open Source',
    links: {
      features: 'Features',
      performance: 'Performance & Privacy',
      modes: 'App Views',
      useCases: 'Use Cases',
      gettingStarted: 'Setup & Compatibility',
      faq: 'FAQ',
      download: 'Download',
      readme: 'Overview (README)',
      compatibility: 'Compatibility Guide',
      architectureDoc: 'Architecture & Benchmarks',
      changelog: 'Release History',
      github: 'GitHub Repository',
      issues: 'Report an Issue',
      releases: 'All Releases',
    },
    copyright: '© 2026 phohoccode · Free open-source project (MIT / Apache-2.0), not affiliated with Apple Inc. or Microsoft Corp.',
  },
  pwa: {
    updateReady: 'A newer version of this page is ready',
    reloadBtn: 'Reload',
    dismissAria: 'Dismiss update notice',
    installWebApp: 'Install as web app',
  },
};
