## Context

`jhrust` is a JHipster 9.5 monolith generated from the Rust blueprint (Axum + Tokio + MongoDB):
entities live in `server/src/models/*.rs` (generated from `moneylover.jdl:13-81`), DTOs with
`validator` in `server/src/dto/*_dto.rs`, services in `server/src/services/`, handlers in
`server/src/handlers/`, and the API is nested in `server/src/main.rs:174-199` under `/api`
entities plus `/api/authenticate` (`server/src/handlers/account.rs:57`).

What already exists on `main`:

- CRUD for Currency, Wallet, Category, Event, Transaction, Budget, RecurringTransaction:
  `./` GET/POST and `/:id` GET/PUT/DELETE per handler (e.g. `server/src/handlers/transaction.rs:22-23`).
- Pagination request parsing `page` / `size` capped at 100 / repeatable `sort`
  (`server/src/dto/pagination.rs:155-176`).
- JWT bearer middleware (`server/src/middleware/auth.rs:50-63`) and a `ROLE_USER` check on each
  handler (e.g. `server/src/handlers/transaction.rs:52`).
- Field validations mirrored from the JDL (`server/src/dto/wallet_dto.rs:124-150` for Wallet).

What does not exist yet — and is therefore spec-only in this change:

- Any owner filter: list services query with an empty document
  (`server/src/services/transaction_service.rs:29` and `:64`) while `owner_id` is merely stored.
- Enum value-set validation: `wallet_type`/`category_type`/`transaction_type` are plain
  `String` fields (length-checked only, `server/src/dto/wallet_dto.rs:128-129`).
- Balance derivation, transfer pairing, budget progress/alert, event totals, recurring
  materialisation, reports, CSV import/export.

## Decisions

### D1. Seven JDL entities are the domain model; references by ObjectId

The clone keeps the seven entities of `moneylover.jdl` and stores relations as `ObjectId`
references in the owning document (as generated: `transaction.rs` has `category_id`,
`wallet_id`, `event_id`, `owner_id`). No new entity in this proposal.
Rejected alternative: embedding transactions inside a wallet document — the ledger is
unbounded and reports query across wallets.

### D2. Enum-like fields are validated strings, not JDL enums

The Rust blueprint generator maps unknown JDL types to `String` and emits no Rust enum, so
`walletType`, `categoryType`, `transactionType`, `budgetPeriod`, `frequency` stay `String` with
the allowed value sets stated in the deltas and enforced in DTO validation.
Rejected alternative: hand-written Rust enums — the next `jhipster-rust jdl` regeneration
would drop or duplicate them.

### D3. Signed amounts, negative money out

`amount` follows the Money Lover CSV sign convention: negative when money leaves the wallet,
positive when it enters. Rejected alternative: unsigned amount plus type — the export format
sends a signed amount, so unsigned storage breaks a loss-free round trip.

### D4. A transfer is two legs sharing `transferGroupId`

Transfers are stored as a negative leg on the source wallet and a positive leg on the
destination, sharing a `transferGroupId`, and are excluded from income/expense totals.
Rejected alternative: one record holding both wallets — the Money Lover export writes one
row per leg and per-wallet balances are derived one wallet at a time.

### D5. `excludeReport` affects reports only

Rows flagged `excludeReport` stay in the ledger and move wallet balances; only report
aggregates, category breakdowns, budgets and event totals ignore them. Rejected alternative:
dropping them from balances too — the owner's loan/repayment rows are real cash movements.

### D6. Amounts are stored in their wallet's currency; the rate is snapshotted

A transaction keeps its own `currencyCode` and stores the `exchangeRate` of that currency at
creation; report aggregation converts using the stored rate.
Rejected alternative (the earlier recommendation, overturned by the owner in the grill round of
2026-12-30): reading the currency's current `exchangeRate` at report time — editing a rate
then rewrites past reports.

### D7. Budgets bind one category, wallet optional

A budget names exactly one category (the field is required in `moneylover.jdl:89`) and an
optional wallet that narrows which transactions count. Rejected alternative: a wallet-level
envelope spanning several categories — Money Lover sets budgets per category, which is the
list the owner keys into manually.

### D8. Ownership is enforced from the token, and audit fields are server-written

Every owned entity is stamped with the authenticated caller as owner; listings and reads are
filtered to that owner; audit fields are set by the service layer and never read from the
body. This closes the gap noted in Context (`transaction_service.rs:29`). Rejected
alternative: leaving the generated unfiltered queries until a later pass — any user would
read another user's ledger.

### D9. CSV import is idempotent by `ID` and never creates named records

The `ID` column is the row identity; a repeated import adds nothing. `Category`, `Account`
and `Event` are matched by name against existing records; unresolved rows are reported with
their row number. Rejected alternatives: auto-creating missing categories/wallets (typos
fork the category tree) and silently skipping rows (hides broken exports).

### D10. Multi-user means isolated accounts, not shared wallets

Every registered account owns its own ledger: registration is open and immediately activated
(email is disabled — `.yo-rc.json` has `enableEmail: false`), administrators manage users and
authorities under `/api/admin/users` and `/api/authorities`, and the profile lives at
`/api/account`. Sharing a wallet between accounts (the Money Lover family plan) is out of
scope for this change set and listed as an open question.
Rejected alternative: shipping shared wallets in the same change — it needs an invite,
membership and per-member permission model that `moneylover.jdl` does not carry.

### D11. Categories stay flat

`Category` has no parent reference (`moneylover.jdl:37-44`) and the clone keeps it flat.
Rejected alternative: a `parent_id` self-reference for Money Lover's sub-categories
("Ăn uống › Trưa") — deferred, no requirement in this change set.

### D12. Month boundaries use Asia/Ho_Chi_Minh

A transaction belongs to the calendar month of its `transactionDate` converted to UTC+7.
Rejected alternative (earlier assumption): UTC boundaries — a 00:30 local transaction on the
1st lands in the previous month.

### D13. Recurring rules evaluate on read and through an explicit trigger

The rule list read and an explicit trigger operation share one idempotent evaluation, so a
rule due on a date creates at most one transaction for that date.
Rejected alternative: a background scheduler — the repo has none and the learning build does
not need one.

### D14. One active budget per category, wallet scope and period

Creating or activating a second overlapping budget for the same combination is rejected 409.
Rejected alternative: allowing several overlapping budgets — no requirement needs it and the
owner keys one amount per category.

### D15. Wallet balance is derived, not stored

`currentBalance` is computed on read from `initialBalance` plus the net signed sum of the
wallet's transactions. Rejected alternative (earlier spec text): maintaining a stored
`currentBalance` on every write — a concurrent write can lose an update.

### D16. Deleting a user cascades to their records

Deleting a user deletes their Wallet, Category, Event, Transaction, Budget and
RecurringTransaction rows; other users' records are untouched. Rejected alternative: leaving
rows orphaned with a dangling `owner_id` (`server/src/handlers/user.rs:410-422` deletes only
the user document today).

## Grill round (2026-12-30)

Nine questions put to the owner; the owner answered "yes to all", accepting every
recommendation. Each line is carried by the delta named.

| Question | Answer | Carried by |
|---|---|---|
| Q1 sub-category hierarchy | flat, no `parent_id` | D11 |
| Q2 shared wallets | isolated accounts only | D10, `user-access-control` — Per-user ownership isolation |
| Q3 deleting a user | cascade to owned records | D16, `multi-user-management` — Deleting a user removes owned records |
| Q4 registration | open, activated immediately, `ROLE_USER` | D10, `multi-user-management` — Self-registration |
| Q5 month boundary timezone | `Asia/Ho_Chi_Minh` | D12, `reporting` — Month boundaries use Asia/Ho_Chi_Minh |
| Q6 recurring trigger | on read + explicit trigger, idempotent per due date | D13, `recurring-transactions` — Evaluation triggers |
| Q7 exchange rate | snapshot on the transaction at creation | D6, `currency-management` — Exchange rate is snapshotted at transaction creation |
| Q8 budget uniqueness | one active per category, wallet scope, period | D14, `budget-management` — One active budget per category |
| Q9 wallet balance | derived on read | D15, `wallet-management` — Wallet balance derived from transactions |

## Decisions ledger

| Decision | Carried by |
|---|---|
| D1 seven JDL entities | `transaction-tracking` — Transaction fields |
| D2 validated string enums | `wallet-management` — Wallet identity and type; `category-management` — Category identity and type |
| D3 signed amounts | `transaction-tracking` — Signed amount convention |
| D4 paired transfer legs | `transaction-tracking` — Transfer legs are paired |
| D5 excludeReport scope | `transaction-tracking` — Exclude Report flag keeps rows out of aggregates; `reporting` — Monthly income and expense summary |
| D6 rate snapshotted on the transaction | `currency-management` — Exchange rate is snapshotted at transaction creation |
| D7 one-category budgets | `budget-management` — Budgets are per category |
| D8 ownership + audit from token | `user-access-control` — Per-user ownership isolation; Audit fields |
| D9 idempotent CSV import | `transaction-import-export` — CSV import is idempotent by ID; CSV import name resolution |
| D10 isolated multi-user accounts | `multi-user-management` — Self-registration; Administrator user management; `user-access-control` — Per-user ownership isolation |
| D11 flat categories | `category-management` — Category identity and type (no parent field) |
| D12 month boundary UTC+7 | `reporting` — Month boundaries use Asia/Ho_Chi_Minh |
| D13 recurring evaluation triggers | `recurring-transactions` — Evaluation triggers |
| D14 one budget per category/scope/period | `budget-management` — One active budget per category |
| D15 derived wallet balance | `wallet-management` — Wallet balance derived from transactions |
| D16 cascade user delete | `multi-user-management` — Deleting a user removes owned records |

## Risks

- **Owner filter misses one entity**: a filtered service and an unfiltered one ship side by
  side. Mitigation: one ownership test per entity handler in the implementation.
- **Derived balance query cost**: computing `currentBalance` on read scans the wallet's
  transactions. Mitigation: index `transactions.wallet_id` and measure on a large wallet.
- **Month boundary conversion bug**: an off-by-one in the UTC+7 conversion moves a transaction
  to the wrong month. Mitigation: test the 2026-12-31T17:30:00Z boundary case.
- **Recurrence double-generation**: two evaluations of the same due rule create two
  transactions. Mitigation: advance `nextRunDate` before inserting and test the second run in
  the same day.
- **Stale rate snapshot**: a transaction created with the wrong rate keeps it forever.
  Mitigation: the rate is set server-side at creation from the currency record; the client
  cannot send one.

## Open questions

1. Which currency is the reporting currency and where is it configured? Assumed a single
   configured currency (`VND`).
