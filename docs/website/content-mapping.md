# iDock Website — Single-Owner Content Mapping (Deduplication Contract)

Every piece of information has **one authoritative home** on the landing page. Other sections may link to it or display a 2–4 word cue, never repeat full paragraphs.

| Topic / Information | Authoritative Home | Disclosure Level | Allowed Elsewhere |
| :--- | :--- | :---: | :--- |
| Product positioning (what iDock is + Windows OS) | `Hero` (`#main-content`) | Level 1 (Scan) | Short footer tagline only |
| Interactive live feel (click, type, rotate, audio, switch) | `Hero` (`#hero-product-stage`) | Level 1–2 | 1-click "Try ↑" triggers in `#features` |
| Core capabilities overview (6 pillars + mode scope chips) | `Capabilities` (`#features`) | Level 1 (Scan) | None — no full repetition in Use Cases/Footer |
| USB vs Wi-Fi vs AirPlay visual comparison | `Connectivity` (`#connectivity` inside `#features`) | Level 1–2 | Deep 14-row matrix in `CompatibilityDialog` |
| Real Windows app interface (6 HiDPI captures) & CLI | `Modes Showcase` (`#modes`) | Level 1–2 (CLI Level 3) | Direct jump links from `#features` Photos & Files |
| Real-world everyday workflows | `Use Cases` (`#use-cases`) | Level 1 (Scan) | None |
| Verified hardware benchmarks & test boundaries | `Performance` (`#performance`) | Level 1 KPIs → Level 3 `<details>` | Never repeated in Hero or Download |
| Local-only privacy, MIT/Apache-2.0, verifiable builds | `Performance / Trust` (`#performance`) | Level 1–2 | 1-sentence distinction in Footer |
| System requirements & 3-step setup (Full Control vs AirPlay) | `Getting Started` (`#getting-started`) | Level 1–2 (Tabbed) + Modal | Compact link from `#download` |
| Keyboard shortcuts (9 shortcuts) | `Getting Started` (`#getting-started`) | Level 2 (`<details>`) | Full table in GitHub `README.md` |
| Pre-download edge questions (Developer Mode, folder scope, HEVC, SmartScreen) | `FAQ` (`#faq`) | Level 2 (All collapsed by default) | Short SmartScreen safety tip inside `#download` SHA-256 disclosure |
| Primary stable Windows download, alternate packages, What's New & SHA-256 | `Download` (`#download`) | Level 1 Primary CTA → Level 2 Extras & Notes | Anchor buttons in Header & Hero |
| Essential links, license, copyright | `Footer` | Level 1 | None (zero repeated marketing pitch) |
