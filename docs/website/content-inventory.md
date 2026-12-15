# iDock Website — Phase 01 Content Inventory & Density Audit

> **Measured Baseline:** Commit `bc8a9d4` (`feat/website-customer-experience-overhaul`), measured directly from built `website/dist/vi/index.html` and `website/dist/index.html` (excluding hidden `<dialog>`, `<script>`, `<style>`, `<svg>`).

## 1. Baseline Word Density Metrics (Before Simplification)

| Section | VI Visible Words | VI Long `<p>` (>25w) | EN Visible Words | EN Long `<p>` (>25w) | Classification & Diagnosis |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `Header` | 26 | 0 | 19 | 0 | **Essential** — Can tighten from 5 to 4 primary nav links + Download CTA. |
| `Hero` | 342 *(incl. simulator UI)* | 1 | 270 *(incl. simulator UI)* | 1 | **Essential** — Subtitle slightly long (31w VI / 30w EN); trim to 1 punchy sentence. |
| `Features & Connectivity` | 817 | 10 | 619 | 5 | **Redundant / Heavy** — 6 multi-sentence blocks + 3-column 4-paragraph Connectivity essay repeats capabilities & setup. Replace with concise 1-sentence benefits + visual connection flow diagram. |
| `Modes (Real Captures)` | 297 | 1 | 244 | 0 | **Essential + Supporting** — Trim feature captions to 8–14 words so real screenshots dominate. |
| `Use Cases` | 457 | 8 | 355 | 2 | **Heavy** — 3 paragraphs per row (problem + solution + note) reads like documentation. Collapse to 1 punchy outcome sentence + icon. |
| `Performance & Trust` | 375 visible / 946 total | 4 | 268 visible / 695 total | 3 | **Supporting + Technical** — KPI details & 3 privacy pillars are too verbose; tighten Level 1 captions, keep deep benchmark table in Level 3 `<details>`. |
| `Getting Started & Compatibility` | 548 | 6 | 409 | 3 | **Essential + Contextual** — Showing both setup paths simultaneously + 9 shortcuts creates wall of text. Switch to interactive 2-mode tabbed 3-step guide + Level 2 shortcuts `<details>`. |
| `FAQ` | 196 visible / 737 total | 0 | 138 visible / 568 total | 0 | **Contextual** — Q1 was pre-expanded and 3 questions overlapped Capabilities/Performance. Collapse all by default and tighten to 7 crisp non-overlapping Q&As. |
| `Download` | 246 visible / 331 total | 1 | 171 visible / 229 total | 0 | **Essential + Contextual** — 3 full cards + full What's New block compete for attention. Elevate 1 Primary Recommended Download card; place Portable ZIP / Single EXE + What's New / SHA-256 in clean Level 2 disclosures. |
| `Footer` | 208 | 3 | 151 | 1 | **Redundant** — Final CTA band right after `#download` repeats Hero & Download pitch verbatim. Remove duplicate sales block, keep sleek essential links & 1-line privacy note. |
| **TOTAL** | **3,512** *(4,709 all)* | **34** | **2,644** *(3,559 all)* | **15** | **Target:** Reduce visible words by ~35–48% and long paragraphs by >85% while keeping 100% of verified facts. |
