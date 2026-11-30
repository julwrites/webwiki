# WebWiki Design System & UI Kit

This document is the single source of truth for WebWiki's visual tokens, z-index contract, responsive breakpoint policy, accessibility baselines, and reusable UI Kit primitives across Desktop (`> 768px`) and Mobile (`<= 768px`).

> **Visual Reference:** Open `http://localhost:3000/design-kit.html` in the Docker dev environment to inspect every token swatch, typography specimen, and interactive component in Dark and Light modes at both Mobile (`390px`) and Desktop widths.

---

## 1. Design Principles & Breakpoint Contract

- **Cohesive, Not Dissonant:** Mobile and Desktop share the same GitHub Primer-inspired Dark/Light color palette and typography voice. Mobile adapts layout, elevation, and touch ergonomics for thumb-first reading, quick appending, and editing.
- **Strict Desktop Isolation:** All mobile chrome and layout overrides are strictly scoped under a single canonical breakpoint: **`@media (max-width: 768px)`**. Desktop (`> 768px`) Vim workflows and layout remain untouched.
- **Native Browser UI Theming:** `:root` declares `color-scheme: dark` and `[data-theme="light"]` declares `color-scheme: light`, paired with `<meta name="color-scheme" content="dark light">` in `index.html` so native scrollbars, form controls, and initial paint match the active theme.
- **iOS Safari Zoom Floor:** Because `user-scalable=no` is removed to allow pinch-to-zoom on diagrams and images, **every** mobile text input, search field, textarea, select, and CodeMirror editor (`<= 768px`) MUST enforce `font-size: var(--font-size-input-mobile)` (`16px`).
- **Reduced Motion:** `@media (prefers-reduced-motion: reduce)` zeroes transition durations and disables slide/pulse animations globally.

---

## 2. Design Tokens (`frontend/static/style.css`)

### 2.1 Color, Surface & Glass Tokens

| Token | Dark (`:root`) | Light (`[data-theme="light"]`) | Usage |
|---|---|---|---|
| `--color-canvas-default` | `#0d1117` | `#ffffff` | Primary page & editor canvas |
| `--color-canvas-subtle` | `#161b22` | `#f6f8fa` | Secondary chrome, code blocks, table stripes |
| `--color-canvas-inset` | `#010409` | `#f6f8fa` | Recessed surfaces, active states |
| `--color-canvas-elevated` | `#1c2128` | `#ffffff` | Bottom sheets, overflow menus, toasts |
| `--surface-floating` | `rgba(22, 27, 34, 0.84)` | `rgba(255, 255, 255, 0.86)` | Frosted floating bottom bar & slim header |
| `--surface-floating-border` | `rgba(240, 246, 252, 0.12)` | `rgba(27, 31, 36, 0.12)` | Hairline border for floating glass surfaces |
| `--surface-blur` | `blur(16px) saturate(160%)` | `blur(16px) saturate(160%)` | Backdrop filter for floating chrome |
| `--color-backdrop` | `rgba(1, 4, 9, 0.62)` | `rgba(36, 41, 47, 0.42)` | Scrim behind drawers, sheets, and modals |
| `--color-border-default` | `#30363d` | `#d0d7de` | Primary borders & dividers |
| `--color-border-muted` | `#21262d` | `#d8dee4` | Subtle borders & rules |
| `--color-fg-default` | `#c9d1d9` | `#24292f` | Primary text (AA >= 11:1) |
| `--color-fg-muted` | `#8b949e` | `#57606a` | Secondary labels & metadata (AA >= 5.3:1) |
| `--color-fg-on-emphasis` | `#ffffff` | `#ffffff` | Text/icons on emphasis backgrounds |

### 2.2 Accent & Semantic Status Tokens (WCAG AA Verified)

| Token | Dark (`:root`) | Light (`[data-theme="light"]`) | Contrast / Usage |
|---|---|---|---|
| `--color-accent-fg` | `#58a6ff` | `#0969da` | Links, active icons, text accents |
| `--color-accent-emphasis` | `#1f6feb` | `#0969da` | Primary buttons & Quick Append (`#fff` text = **4.95:1** dark / **5.17:1** light) |
| `--color-accent-emphasis-hover` | `#388bfd` | `#0550ae` | Primary button hover |
| `--color-accent-subtle` | `rgba(88, 166, 255, 0.15)` | `rgba(9, 105, 218, 0.10)` | Active chip / active icon fill |
| `--color-accent-muted` | `rgba(88, 166, 255, 0.40)` | `rgba(84, 174, 255, 0.40)` | Active chip border |
| `--color-success-fg` | `#3fb950` | `#1a7f37` | Synced state, diff additions, toast success |
| `--color-warning-fg` | `#d29922` | `#9a6700` | Conflict warnings, unsaved notices |
| `--color-info-fg` | `#58a6ff` | `#0969da` | Syncing indicator, diff hunks |
| `--color-danger-fg` | `#f85149` | `#cf222e` | Errors, destructive actions, diff deletions |

*(Each semantic status also provides `-bg` and `-border` tokens.)*

### 2.3 Elevation, Focus Rings & Motion

| Token | Role |
|---|---|
| `--shadow-sm` / `--shadow-md` | Subtle lift (segmented active tab) / popovers & toasts |
| `--shadow-floating` | Floating bottom bar capsule |
| `--shadow-sheet` | Bottom sheet top edge shadow |
| `--shadow-modal` | Centered modal dialog shadow |
| `--focus-ring` / `--focus-ring-danger` | Accessible keyboard focus outlines |
| `--ease-standard` | `cubic-bezier(0.16, 1, 0.3, 1)` |
| `--duration-fast` / `--duration-normal` / `--duration-sheet` | `150ms` / `220ms` / `280ms` (all `0ms` under `prefers-reduced-motion: reduce`) |

### 2.4 Typography, Spacing, Radii & Layout Tokens

- **Fonts:** `--font-sans` (system UI stack), `--font-mono` (`'Fira Code'`, system monospace fallback).
- **Mobile Type Scale:** `--font-size-header-mobile: 15px`, `--font-size-reading-mobile: 16px`, `--line-height-reading-mobile: 1.65`, `--font-size-code-mobile: 14px`, `--font-size-input-mobile: 16px` (hard floor).
- **Spacing:** `--space-xs: 4px`, `--space-sm: 8px`, `--space-3: 12px`, `--space-md: 16px`, `--space-5: 20px`, `--space-lg: 24px`, `--space-xl: 32px`.
- **Radii:** `--radius-sm: 4px`, `--radius-md: 6px`, `--radius-lg: 8px`, `--radius-xl: 12px`, `--radius-sheet: 16px`, `--radius-pill: 9999px`.
- **Sizing:** `--touch-target-min: 44px`, `--header-height-mobile: 48px`, `--floating-bar-height: 56px`, `--floating-bar-margin: 12px`, `--accessory-bar-height: 44px`, `--bottom-bar-height: 60px` (desktop), `--drawer-width: 300px`.
- **Safe Area & Visual Viewport:**
  - `--safe-top: env(safe-area-inset-top, 0px)`
  - `--safe-bottom: env(safe-area-inset-bottom, 0px)`
  - `--safe-left: env(safe-area-inset-left, 0px)`
  - `--safe-right: env(safe-area-inset-right, 0px)`
  - `--vvh: 100dvh` (updated dynamically via `window.visualViewport` in Phase 1)
  - `--kb-inset: 0px` (updated dynamically via `window.visualViewport` in Phase 1)

---

## 3. Unified Z-Index Contract

Never use hardcoded numeric `z-index` values. Every overlay layer maps to one of these tokens:

| Token | Value | Layer |
|---|---|---|
| `--z-base` | `0` | Main `.content`, `.markdown-body` |
| `--z-editor-overlay` | `100` | CodeMirror Vim cursor layer |
| `--z-sticky-header` | `200` | `.mobile-header` (auto-hiding read header & pinned edit header) |
| `--z-floating-bar` | `300` | Desktop `.bottom-bar`, `.mobile-floating-bar`, `.editor-accessory-bar` |
| `--z-dropdown` | `400` | `.overflow-menu`, `.git-menu-popup` |
| `--z-drawer-backdrop` | `500` | `.drawer-overlay` |
| `--z-drawer` | `510` | `.drawer` |
| `--z-sheet-backdrop` | `600` | `.sheet-backdrop`, `.command-palette-overlay` |
| `--z-sheet` | `610` | `.sheet`, `.command-palette-modal` |
| `--z-modal-backdrop` | `700` | `.modal-overlay` (Settings, History, Conflict, Inline Re-auth) |
| `--z-modal` | `710` | `.modal` |
| `--z-toast` | `800` | `.toast-stack` |
| `--z-tooltip` | `900` | Tooltips |

---

## 4. UI Kit Component Primitives

All 12 reusable CSS primitives live in `frontend/static/style.css` and are demonstrated in `frontend/static/design-kit.html`:

1. **Buttons (`.btn`, `.btn-primary`, `.btn-ghost`, `.btn-danger`, `.btn-sm`, `.btn-block`)** — Solid WCAG AA primary fill (`--color-btn-primary-bg`), visible `:focus-visible` ring.
2. **Icon Buttons (`.btn-icon`, `.btn-icon-touch`, `.btn-icon.active`, `.btn-icon-danger`)** — `.btn-icon-touch` enforces `44×44px` minimum hit target.
3. **Segmented Control (`.segmented-control`, `.segmented-option`, `.segmented-option.active`)** — Used for Mobile Edit `Edit | Preview` switching (`role="tablist"`).
4. **Format Chips (`.chip-group`, `.chip`, `.chip.active`)** — Pill toggles for Quick Append (`Timestamp`, `Bullet`, `Checklist`, `Plain` with `role="radiogroup"`).
5. **Slim Top Header (`.mobile-header`, `.mobile-header--hidden`, `.mobile-header--pinned`, `.mobile-header-title`, `.sync-pill`)** — Frosted `48px` + safe-area header with progressive sync status pill (`syncing` / `error` / `conflict` only).
6. **Floating Bottom Bar (`.mobile-floating-bar`, `.floating-search-pill`, `.floating-action-btn`, `.floating-action-btn--primary`)** — Floating capsule centered on the Search pill with thumb-zone order `[ ☰ ] [ 🔍 Search ] [ ✎ ] [ ＋ ]`.
7. **Overflow Menu (`.overflow-menu`, `.overflow-menu-item`, `.overflow-menu-item--danger`, `.overflow-menu-divider`)** — `44px`-tall touch menu items (`role="menu"`).
8. **Bottom Sheet (`.sheet-backdrop`, `.sheet`, `.sheet-handle`, `.sheet-header`, `.sheet-body`, `.sheet-footer`)** — Anchored to `bottom: var(--kb-inset)` and capped by `var(--vvh)`.
9. **Inline Error / Retry Banner (`.inline-banner`, `--error`, `--warning`, `--info`)** — Non-blocking replacement for `alert()` / `confirm()` with `role="alert"`.
10. **Toast Stack (`.toast-stack`, `.toast`, `--success`, `--error`, `--info`)** — Pill notifications positioned above the floating bar (`role="status" aria-live="polite"`).
11. **Interactive Task Checkbox (`.task-list-item`, `.task-checkbox-hit`, `.task-checkbox`)** — Custom `appearance: none` checkbox with SVG `mask`, `44×44px` touch wrapper, `:focus-visible` ring, `:disabled` state, and `forced-colors` support.
12. **Keyboard Accessory Bar (`.editor-accessory-bar`, `.accessory-btn`, `.accessory-divider`)** — Single-row horizontally scrollable formatting bar anchored to `bottom: var(--kb-inset)`.

---

## 5. Iconography (`frontend/src/components/icons.rs`)

All icons use a `24×24` viewBox, `fill="none"`, `stroke="currentColor"`, `stroke-width="2"`, `stroke-linecap="round"`, `stroke-linejoin="round"`, and accept `IconProps { size: u32, class: Classes }` (zero-arg compatible).
