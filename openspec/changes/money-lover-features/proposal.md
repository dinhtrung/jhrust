## Why

`jhrust` is a JHipster-Rust clone (Axum + MongoDB) of the personal-finance app Money Lover
(moneylover.me), the app the owner uses daily and exports CSV from. The domain model already
lives in `moneylover.jdl:13-97` (seven entities: Currency, Wallet, Category, Event, Transaction,
Budget, RecurringTransaction) and the generated CRUD runs under `/api`, but no spec states what
the product must do: which Money Lover features the clone covers, what every field means, and
how Money Lover semantics carry over — signed amounts, the `Exclude Report` flag, paired transfer
legs, event grouping, category-scoped budgets. Feature work (reporting, import/export, ownership,
recurrence) is unplanable until that contract exists.

## What Changes

- Add one OpenSpec change set that writes the Money Lover feature contract as eleven new
  capabilities, each derived from `moneylover.jdl` and the owner's real Money Lover export
  (`ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`).
- Mark the repository's purpose in `README.md`: non-profit, learning-only clone of Money
  Lover, not affiliated with Money Lover and not offered commercially.
- Record the 2026-12-30 grill round: the owner accepted every recommendation (nine answers)
  and the affected decisions/deltas were rebuilt — D6 rewritten (rate snapshotted on the
  transaction), new D11–D16 (flat categories, UTC+7 month boundary, recurring evaluation
  triggers, one budget per category, derived wallet balance, cascade user delete).
- Close the contract gaps found in review with a follow-up round (D17–D26): one base reporting
  currency and rate direction; `Transaction.externalId` for CSV identity and sign-inferred
  import type; overlapping-range budget uniqueness (`WEEKLY` = one week); recurring catch-up
  in UTC+7; named routes for reports, export/import, transfers and the recurring trigger;
  `includeArchived=true` listing filter; admin-only currency writes; negative wallet initial
  balance; TRANSFER categories kept but unlinkable; token lifetime after user deletion.
- No code change in this MR: docs-only. Implementation tasks are listed in `tasks.md` and
  remain unticked; each capability lands as its own implementation change.

### Known Money Lover feature inventory

| Money Lover feature | Covered by |
|---|---|
| Wallets/accounts (cash, bank, credit card, savings, e-wallet) | `wallet-management` |
| Credit-card terms (limit, statement day, due day) | `wallet-management` |
| Transactions: note, amount, date, category, wallet, event, currency | `transaction-tracking` |
| Income / expense / transfer, paired transfer legs | `transaction-tracking` |
| Exclude from report (loans, debts, transfers) | `transaction-tracking`, `reporting` |
| Expense / income categories with icon and colour | `category-management` |
| Budgets per category, period and alert threshold | `budget-management` |
| Events (trips, Tết, projects) grouping transactions | `event-tracking` |
| Recurring transactions / bills | `recurring-transactions` |
| Multi-currency wallet and exchange rate | `currency-management` |
| Monthly income/expense summary, category breakdown, net cash flow | `reporting` |
| CSV export/import in the Money Lover 9-column format | `transaction-import-export` |
| Login, roles, per-user data, audit trail | `user-access-control` |
| Multiple user accounts: self-registration, own profile, password change, admin user management, authorities | `multi-user-management` |

### Not in this change set (known Money Lover features deferred)

- Sub-category hierarchy (Money Lover nests e.g. "Ăn uống › Trưa") — not modelled in
  `moneylover.jdl:37-44`; open question in `design.md`.
- Debt / loan ledger module, savings goals, shared/family wallets, cloud multi-device sync,
  bank-statement sync, receipt attachments, PIN/biometric lock, push notifications, native
  mobile apps — none modelled in `moneylover.jdl`, all outside the web clone's first contract.
- React client UI — this change set is API-contract only; UI requirements wait for a separate
  delta spec once the API is implemented.
- CSV re-import of transfer legs — the nine-column export has no type column; transfer legs
  export with empty `Category` and import treats rows by amount sign until a real Money Lover
  export sample defines transfer encoding (`design.md` Open question 2).

## Capabilities

### New Capabilities

- `wallet-management`: money-holding accounts, balances, credit-card terms, archive, report exclusion.
- `transaction-tracking`: ledger entries, signed amounts, transfer pairs, exclude-report flag, pagination.
- `category-management`: typed expense/income categories, ordering, archive.
- `budget-management`: per-category budgets with period, progress and alert threshold.
- `event-tracking`: named time-bounded events grouping transactions.
- `recurring-transactions`: scheduled rules that materialise transactions.
- `currency-management`: currency catalogue and exchange rates.
- `reporting`: monthly totals, category breakdown, excluded-transaction section.
- `transaction-import-export`: Money Lover CSV export and import.
- `user-access-control`: JWT auth, roles, ownership and audit fields.
- `multi-user-management`: self-registration, remember-me session, own profile, password change,
  admin user management, authorities catalogue, credential-free user directory.

### Modified Capabilities

<!-- none -->

## Impact

- `openspec/changes/money-lover-features/`: `proposal.md`, `design.md`, `tasks.md`,
  `question.md`, `.openspec.yaml` and eleven `specs/<capability>/spec.md` files.
- `README.md`: adds the non-profit, learning-only project notice at the top.
- No source, dependency, schema or migration change.
- Grounded in `moneylover.jdl:13-97`, `server/src/main.rs:174-199`,
  `server/src/handlers/*.rs` and `server/src/dto/*_dto.rs` as they stand on `main`.
