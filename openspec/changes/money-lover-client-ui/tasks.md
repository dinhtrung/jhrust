# Tasks — money-lover-client-ui

Unbuilt plan; tick each task with the evidence named. UI screens depend on the API waves in
`money-lover-features`; group 2 can start immediately, API-dependent groups wire in as their
endpoint task is green.

## 1. Backend support deltas (small additions to the API contract)

- [ ] 1.1 Add filter query parameters to `GET /api/transactions`: `type`, `walletId`, `categoryId`, `eventId`, `from`, `to`, `excludeReport`, `q` (note contains), combined with `page`/`size`/`sort`, owner-scoped, with `X-Total-Count` reflecting the filters — Evidence: server tests `transaction_filter_by_wallet_and_type`, `transaction_filter_date_range_utc7`, `transaction_filter_respects_owner`, `transaction_filter_total_count`.
- [ ] 1.2 Include the base reporting currency code in the `GET /api/reports/monthly` response (`currencyCode`) — Evidence: server test `monthly_report_carries_base_currency`.
- [ ] 1.3 Include derived `spent`, `alerted`, `periodStart`, `periodEnd` on budget read responses — Evidence: server tests `budget_read_includes_spent_and_alerted`, `budget_period_bounds_returned`.
- [ ] 1.4 Return the created count and due dates from `POST /api/recurring-transactions/evaluate` — Evidence: server test `evaluate_returns_created_count`.

## 2. Impeccable setup and design foundation (`client-design-quality`)

- [ ] 2.1 Run `npx impeccable install --providers=claude,codex --scope=project`, commit the skill for both harnesses, `.impeccable/config.json` and the documented `.gitignore` block for ephemeral `.impeccable` outputs; verify `npx impeccable doctor` — Evidence: `.claude/skills/impeccable` and Codex skill present; `npx impeccable doctor` reports healthy; `.gitignore` contains the block.
- [ ] 2.2 Run `/impeccable init` to write `PRODUCT.md` (owner's personal Money Lover replacement, Vietnamese finance context, constraints) and commit it — Evidence: `PRODUCT.md` reviewed and approved.
- [ ] 2.3 Run `/impeccable shape` for the app flows and visual direction; record the chosen direction and owner approval in the change notes, then `/impeccable document` to write `DESIGN.md` with tokens and component rules; commit — Evidence: `DESIGN.md` committed with colour, type, spacing, radius, elevation, motion tokens.
- [ ] 2.4 Add `client/package.json` script `impeccable:detect` running the detector over the client source (non-zero on findings) and record the baseline scan — Evidence: `npm --prefix client run impeccable:detect` exits 0 after the redesign and non-zero on a seeded finding.

## 3. App shell, navigation and shared components (`client-shell-navigation`)

- [ ] 3.1 Build the authenticated workspace shell: dashboard landing at `/`, persistent navigation for every domain, role-gated admin link, anonymous redirect — Evidence: vitest `app-shell.spec.tsx`; Playwright `shell-navigation.pw.ts`.
- [ ] 3.2 Add the Vietnamese (`vi`) i18n catalogue with full key parity to `en` and language selection through the account `langKey`; remove hardcoded display strings — Evidence: parity test `i18n-catalogue-parity.spec.ts`; Playwright `locale-switch.pw.ts`.
- [ ] 3.3 Add money/date formatting utilities: currency decimal places, VND grouping, `DD/MM/YYYY` in `Asia/Ho_Chi_Minh`, `YYYY-MM` periods and localized labels — Evidence: vitest `format.spec.ts` including the 2026-12-31T17:30:00Z case.
- [ ] 3.4 Implement the responsive shell (drawer navigation, table-to-card or scroll containers) verified at 360, 768 and 1440 widths — Evidence: Playwright `responsive.pw.ts` and desktop/mobile screenshots.
- [ ] 3.5 Add shared loading, empty, error-with-retry, toast and 401-to-sign-in handling used by every data screen — Evidence: vitest `ui-states.spec.tsx`; Playwright `session-expiry.pw.ts`.
- [ ] 3.6 Implement light and dark themes with OS default, persisted toggle and tokens from `DESIGN.md`; remove JHipster demo home content and branding — Evidence: Playwright `theme-toggle.pw.ts`; screenshots in both themes; no JHipster text in the app.

## 4. Transaction ledger (`client-ledger`)

- [ ] 4.1 Build the ledger list with URL-persisted server filters (period, type, wallet, category, event, note search, include excluded), pagination, sorting and total count, plus archived reference labels — Evidence: vitest `ledger-filters.spec.tsx`; Playwright `ledger-list.pw.ts`.
- [ ] 4.2 Build the transaction detail screen with snapshotted rate, audit fields, transfer sibling link and not-found state — Evidence: vitest `transaction-detail.spec.tsx`; Playwright `transaction-detail.pw.ts`.
- [ ] 4.3 Build create/edit transaction form: type + positive amount mapped to signed API value, type-matching category picker, wallet currency default, read-only rate, exclude-report, event link, inline server errors — Evidence: vitest `transaction-form.spec.tsx`; Playwright `transaction-create-edit.pw.ts`.
- [ ] 4.4 Build the transfer form calling `POST /api/transactions/transfer` with paired-leg display and same-wallet error handling — Evidence: Playwright `transfer.pw.ts`.
- [ ] 4.5 Add delete confirmation naming the transaction and amount, with total refresh and cancel path — Evidence: Playwright `transaction-delete.pw.ts`.

## 5. Wallets, categories and currencies (`client-wallets-categories`)

- [ ] 5.1 Build the wallet list/cards with derived `currentBalance`, badges, `includeArchived` toggle and archive/unarchive actions — Evidence: vitest `wallet-list.spec.tsx`; Playwright `wallets.pw.ts`.
- [ ] 5.2 Build the wallet create/edit form with conditional credit-card fields, negative initial balance and mirrored validation — Evidence: vitest `wallet-form.spec.tsx`; Playwright `wallet-edit.pw.ts`.
- [ ] 5.3 Build the category list grouped by type in API order with archive toggle and `includeArchived` — Evidence: vitest `category-list.spec.tsx`; Playwright `categories.pw.ts`.
- [ ] 5.4 Build the category create/edit form with icon and colour pickers, `sortOrder`, TRANSFER explanation and inline errors — Evidence: vitest `category-form.spec.tsx`; Playwright `category-edit.pw.ts`.
- [ ] 5.5 Build the currency catalogue screen: read view for all users, admin write controls, base reporting currency marker, 409 duplicate message — Evidence: vitest `currency-screen.spec.tsx`; Playwright `currencies.pw.ts`.

## 6. Dashboard (`client-dashboard`)

- [ ] 6.1 Build the monthly summary with month picker bound to the `period` query and report totals in the base currency — Evidence: vitest `dashboard-summary.spec.tsx`; Playwright `dashboard.pw.ts`.
- [ ] 6.2 Build the category breakdown with count, average, accessible visual comparison and click-through to the filtered ledger — Evidence: Playwright `dashboard-breakdown.pw.ts`.
- [ ] 6.3 Build the excluded section, recent transactions, quick actions and the new-account guided empty state — Evidence: vitest `dashboard-empty.spec.tsx`; Playwright `dashboard-empty.pw.ts`.

## 7. Planning features (`client-planning`)

- [ ] 7.1 Build the budget list with progress, remaining, wallet scope, alert state and the create/edit form with period validation and 409 conflict message — Evidence: vitest `budget-form.spec.tsx`; Playwright `budgets.pw.ts`.
- [ ] 7.2 Build the event list/detail with total, count, linked transactions, create/edit form and delete-detach confirmation — Evidence: vitest `event-detail.spec.tsx`; Playwright `events.pw.ts`.
- [ ] 7.3 Build the recurring list and form with pause/resume and interval/frequency validation — Evidence: vitest `recurring-form.spec.tsx`; Playwright `recurring.pw.ts`.
- [ ] 7.4 Add the explicit evaluate-now action calling `POST /api/recurring-transactions/evaluate` and reporting the created count — Evidence: Playwright `recurring-evaluate.pw.ts`.

## 8. CSV exchange (`client-csv-exchange`)

- [ ] 8.1 Add the export action downloading the `.csv` from `GET /api/transactions/export` with failure feedback — Evidence: vitest `csv-exchange.spec.tsx`; Playwright `csv-export.pw.ts`.
- [ ] 8.2 Add the import picker/drop zone, non-CSV guard, confirmation naming the file and single-submit guard — Evidence: Playwright `csv-import-guard.pw.ts`.
- [ ] 8.3 Surface header validation errors naming the missing column and stating no rows were created — Evidence: Playwright `csv-import-header.pw.ts`.
- [ ] 8.4 Build the import result report with created, skipped and unresolved rows (row number + reason) — Evidence: Playwright `csv-import-result.pw.ts`.

## 9. Account and admin (`client-account-access`)

- [ ] 9.1 Restyle sign-in and registration with remember-me, inline errors and the product identity — Evidence: Playwright `auth.pw.ts`.
- [ ] 9.2 Build the own-profile and change-password screens with read-only login, language switch and inline errors — Evidence: Playwright `profile.pw.ts`.
- [ ] 9.3 Build the admin user management (pagination, CRUD, authority assignment, cascade-delete warning) and authorities catalogue screens with admin-only routing — Evidence: Playwright `admin-users.pw.ts`; non-admin route test.

## 10. Design quality gates and verification (`client-design-quality`)

- [ ] 10.1 Run `/impeccable critique` on every primary screen; attach reports and resolve all P0/P1 findings — Evidence: critique reports for each primary screen with no open P0/P1.
- [ ] 10.2 Run `/impeccable audit` per primary screen; attach reports with no P0/P1 findings — Evidence: audit reports attached.
- [ ] 10.3 Run the detector on the source and on the rendered dev server (`http://localhost:9000`); resolve all findings or record explained waivers in `DESIGN.md` — Evidence: `npx impeccable detect client/src` and rendered scan report zero unexplained findings.
- [ ] 10.4 Run `/impeccable polish` and `/impeccable harden` over the finished screens and record fixes — Evidence: slice notes list the passes and fixes.
- [ ] 10.5 Run the full client verification: Vitest suite, Playwright e2e journeys, lint and the detector script — Evidence: `npm --prefix client test`, Playwright run, `npm --prefix client run lint`, `npm --prefix client run impeccable:detect` all green; light/dark desktop/mobile screenshots attached.
