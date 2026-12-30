## Why

The API contract for the Money Lover clone is being implemented from
`openspec/changes/money-lover-features/`, but the client is still the generator's default
JHipster React scaffold: a Bootswatch "Darkly" theme, a "Welcome, Java Hipster!" home page,
generic table/form CRUD for the seven entities, and no screens for reports, CSV import/export,
transfers, budget progress, event totals, recurring evaluation or multi-user admin flows. The
owner wants a client UI that feels finished and distinctive — built with Impeccable
(https://impeccable.style) as the design method and quality gate — not a stock admin template.

## What Changes

- Add one OpenSpec change set for the client UI with eight new capabilities: app shell and
  navigation, monthly dashboard, transaction ledger, wallets/categories/currencies management,
  planning (budgets, events, recurring rules), CSV exchange, account/admin screens, and the
  Impeccable design-quality workflow.
- Require Impeccable to be installed project-scope and used as the design process and gate:
  `PRODUCT.md` and `DESIGN.md` written before screens, `/impeccable shape` for flows and
  visual direction, and `critique`, `audit` and `detect` gates with no unexplained findings
  before a UI slice is done.
- Define each screen's behavior against the API contract in `money-lover-features`, and name
  the small server additions the UI needs (transaction list filters, base currency on the
  report, budget progress fields, evaluate result count).
- No code change in this MR: docs-only. Implementation tasks are listed in `tasks.md` and
  remain unticked.

### Capabilities

- `client-shell-navigation`: authenticated workspace shell, navigation, locales, money/date
  formatting, responsive layout, loading/empty/error states, light/dark themes, accessibility.
- `client-dashboard`: monthly income/expense/net, category breakdown, excluded section,
  recent transactions and quick actions.
- `client-ledger`: transaction list with filters, detail, create/edit/delete, transfers.
- `client-wallets-categories`: wallets, categories and the currency catalogue screens.
- `client-planning`: budgets with progress/alert, events with totals, recurring rules with
  pause/resume and the evaluate trigger.
- `client-csv-exchange`: Money Lover CSV export download and import with a resolution report.
- `client-account-access`: sign-in, registration, own profile, password change and admin
  user/authorities management.
- `client-design-quality`: Impeccable installation, `PRODUCT.md`/`DESIGN.md`, design direction
  and the critique/audit/detect gates.

### Out of scope

- Native mobile apps, desktop wrappers, bank sync, receipt OCR and other features deferred in
  `money-lover-features`.
- Backend business-logic changes beyond the small query/response additions named in
  `design.md` "API dependencies"; the API contract remains `money-lover-features`.
- Fixing a specific palette or typography here: the visual direction is chosen with the owner
  through Impeccable `shape` and recorded in `DESIGN.md`; this change set fixes the quality
  gates, not the look.

## Tracking

- GitHub issue: https://github.com/dinhtrung/jhrust/issues/2
- API contract this UI consumes: `openspec/changes/money-lover-features/`

## Impact

- `openspec/changes/money-lover-client-ui/`: `proposal.md`, `design.md`, `tasks.md`,
  `.openspec.yaml` and eight `specs/<capability>/spec.md` files.
- Implementation (later, not this MR): `client/`, `.claude/`/`.codex/` Impeccable skill
  install, `.impeccable/` shared artifacts, `PRODUCT.md`, `DESIGN.md`, `client/package.json`,
  and the small server additions listed in `design.md`.
- Grounded in `client/src/app/routes.tsx`, `client/src/app/entities/routes.tsx`,
  `client/src/app/entities/menu.tsx`, `client/src/app/modules/home/home.tsx`,
  `client/src/app/app.scss`, `client/package.json`, `client/playwright.config.ts` and
  `client/vite.config.ts` as they stand on `main` at `16c28d3`.
