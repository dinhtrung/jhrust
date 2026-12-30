## Context

The client is the generated JHipster React app under `client/`:

- Stack: React 19, Vite 8 (dev server on port 9000 proxying `/api` to the backend on 8080),
  Redux Toolkit, react-router 8, react-hook-form, `react-jhipster` for i18n/auth, Bootstrap
  5.3 + Bootswatch "Darkly" SCSS (`client/src/app/app.scss`).
- Screens: generated CRUD for the seven entities (`client/src/app/entities/routes.tsx`:
  currency, wallet, category, event, transaction, budget, recurring-transaction), account
  modules, login, and the JHipster administration module. The home page is still the
  "Welcome, Java Hipster!" boilerplate (`client/src/app/modules/home/home.tsx`).
- Locales: `en` and `de` only (`client/src/i18n/`); default locale `en`.
- Tests: Vitest + Testing Library; Playwright config at `client/playwright.config.ts`
  (`test/playwright/e2e`, `*.pw.ts`, base URL `http://localhost:8080/` or
  `E2E_BASE_URL`).
- Missing vs the API contract: reports/dashboard, CSV import/export, transfer flow, budget
  progress/alert, event totals, recurring evaluate trigger, wallet derived balance/cards,
  archive filtering, and every multi-user/admin screen that the generated scaffold lacks.

The API contract lives in `openspec/changes/money-lover-features/` (11 capabilities, being
implemented in waves). This change set specifies the client UI that consumes it and the
Impeccable workflow that keeps its quality high. Tracking issue:
https://github.com/dinhtrung/jhrust/issues/2.

## Decisions

### U1. Enhance the generated React client in place

Keep React 19, Vite, Redux Toolkit, react-router, react-hook-form and the `react-jhipster`
auth/i18n plumbing; replace the visual layer and build the missing screens on top. No
framework rewrite.
Rejected alternative: rebuilding the UI in a new framework — throws away working auth,
routing and test wiring for no product gain.

### U2. Impeccable is the design process and the gate

Impeccable (https://impeccable.style) is installed project-scope for the rig's coding tools
(`npx impeccable install --providers=claude,codex --scope=project`), its skill and shared
artifacts are committed, and its commands are used deliberately:

- `/impeccable init` writes `PRODUCT.md`; `/impeccable document` writes `DESIGN.md`.
- `/impeccable shape` plans the screen flows and visual direction with the owner before
  bulk screen work.
- Before a UI slice is declared done: `/impeccable critique` (scored UX review, no unresolved
  P0/P1), `/impeccable audit` (no P0/P1), `npx impeccable detect` on source and on the
  rendered dev server (zero unexplained findings), plus `polish` and `harden` passes on the
  finished slice.
- The detector also runs as an npm script so it is repeatable outside the agent.

Rejected alternative: a free-form restyle without artifacts or gates — the result drifts
between screens and regresses to template defaults.

### U3. Visual direction is chosen through Impeccable `shape`, then recorded in DESIGN.md

This spec requires a distinctive, coherent identity and forbids the generator's default look
(Bootswatch Darkly + JHipster home); it does not prescribe a palette or typeface. The owner
picks the direction from `shape` options; `DESIGN.md` records tokens (colour, type, spacing,
radius, elevation, motion) and component rules that every screen follows.
Rejected alternative: fixing a look in the spec — the owner asked for "outstanding" through
Impeccable, whose value is the shaped, non-generic direction.

### U4. Vietnamese and English, selected by the account's `langKey`

The UI ships complete `en` and `vi` catalogues; the existing `langKey` profile setting picks
the locale and switching it changes the UI language. New components read every string from
i18n. Vietnamese finance copy is reviewed by the owner or dev-design.
Rejected alternative: English-only — the owner's data (wallets, categories, notes) and
Money Lover usage are Vietnamese.

### U5. The client follows the API contract; small server additions are named explicitly

The UI implements no business rules the API owns (sign rules, derived balance, budget
progress, report conversion, ownership, audit). Where a screen needs data the
`money-lover-features` contract does not expose yet, this change names the addition in
"API dependencies" below and a task in `tasks.md`; the backend remains the source of truth.
Rejected alternative: computing ledger totals, balances or budget spent in the browser from
a paged list — wrong for large ledgers and duplicates server logic.

### U6. Display conventions

Amounts show in the currency of their record (transaction currency code/symbol with the
catalogue's `decimalPlaces`); aggregates and reports show in the base reporting currency
labelled with its code. Dates display in `Asia/Ho_Chi_Minh` as `DD/MM/YYYY`; report periods
are `YYYY-MM` in the URL and localized in the label. Income and expense are distinguishable
by sign and label, never by colour alone.
Rejected alternative: converting every row to the base currency — hides what was actually
entered in a foreign-currency wallet.

### U7. Two coherent themes

Light and dark themes with a persistent toggle; the initial theme follows the OS
`prefers-color-scheme`; a stored choice wins. Both themes meet the accessibility contrast
rules and are captured in the screenshot evidence.
Rejected alternative: single theme — the current generator is dark-only, and the owner's
evening daily use across light/dark desktops should not force one.

### U8. Client testing: Vitest, Playwright e2e and Impeccable gates

Unit/component tests cover formatting utilities, forms, filters and state mapping. Playwright
e2e (`*.pw.ts`) covers the primary journeys against a running backend: register/sign-in,
create wallet + category + transaction, transfer, dashboard totals, CSV export/import,
budget/event/recurring flows, admin user management. Impeccable gates cover design quality.
Each UI slice attaches screenshots (desktop + mobile, light + dark) and detector/critique
output as evidence.
Rejected alternative: screenshot-only review — misses behaviour regressions in filters,
forms and error states.

### U9. Server-authoritative validation with friendly client mirrors

Forms mirror the API's constraints for immediate feedback (required fields, ranges, sign and
type rules, period bounds), but the server stays authoritative: 400/409 responses are shown
next to the action with the server's message (for example the 409 duplicate-budget or
duplicate-currency-code conflict), never swallowed or replaced by a generic error.
Rejected alternative: client-only validation — drifts from the backend and hides real
conflicts.

### U10. No generator leftovers in the user experience

The JHipster demo home content, promotional links and default Bootswatch look are removed
from the user-facing app. The generated admin extras (metrics, health, logs, docs) are not
part of the product navigation; admin user management and the authorities catalogue remain.
Rejected alternative: keeping the generator home — the first screen a user sees would still
be "Welcome, Java Hipster!".

## API dependencies (small server additions)

These extend the `money-lover-features` contract; each has a task in `tasks.md` and must land
before the screen that uses it is wired.

| Endpoint | Addition | Used by |
|---|---|---|
| `GET /api/transactions` | Filter query parameters `type`, `walletId`, `categoryId`, `eventId`, `from`, `to`, `excludeReport`, `q` (note contains), combined with `page`/`size`/`sort`; `X-Total-Count` reflects the filters; still owner-scoped | Ledger list filters, event detail linked transactions, dashboard recent list |
| `GET /api/reports/monthly` | Response includes `currencyCode` of the base reporting currency | Dashboard and report labels |
| `GET /api/budgets` | Each budget carries derived `spent`, `alerted`, `periodStart`, `periodEnd` | Budget progress and alert state |
| `POST /api/recurring-transactions/evaluate` | Response carries the count of created transactions (and the due dates) | Evaluate-now feedback |

Existing contract facts the UI relies on: `GET /api/events/:id` exposes the event total and
contributing transaction count; `GET /api/transactions` returns `X-Total-Count`; every owned
entity is owner-scoped; `ROLE_ADMIN` gates `/api/admin/users`, `/api/authorities` writes and
currency writes.

## Risks

- **Impeccable install needs network and Node** on first run (the engine downloads once).
  Mitigation: run `npx impeccable install` and `npx impeccable doctor` first in the slice;
  fall back to `IMPECCABLE_OFFLINE=1` if the network is blocked and report it loudly.
- **API waves are still landing**: UI wiring can precede the backend. Mitigation: start with
  Impeccable setup, `PRODUCT.md`/`DESIGN.md`, shell and existing CRUD screens; wire each
  API-dependent screen only after its endpoint task is green, and stub fixtures in unit tests.
- **Bootstrap/Bootswatch coupling**: restyling around generated Bootstrap components can
  leave mixed default styles. Mitigation: `audit` and `critique` every primary screen; the
  detector scans the rendered dev server for contrast/text-size issues.
- **Design direction is subjective**: gates measure craft, not taste. Mitigation: the owner
  approves the direction from `shape` before bulk screen work.
- **Vietnamese copy quality**: machine-translated finance terms read poorly. Mitigation:
  native review of the `vi` catalogue before the slice closes.
- **Rendered-page detector needs a running server**: source scans do not catch contrast or
  tiny text. Mitigation: the evidence run starts the client dev server (port 9000) and the
  backend, and scans `http://localhost:9000`.

## Open questions

1. Should new accounts default to Vietnamese (`vi`) instead of the current `en`? This spec
   keeps the existing `langKey` default and requires a complete `vi` catalogue.
2. Which visual direction? Chosen with the owner through `/impeccable shape` and recorded in
   `DESIGN.md`.
3. Should the generated JHipster admin extras (metrics, health, logs) stay reachable for the
   owner? This spec hides them from product navigation; U10 can be relaxed if wanted.
