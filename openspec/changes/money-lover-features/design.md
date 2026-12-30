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
aggregates, category breakdowns, budgets and event totals ignore them. Transactions on a
wallet whose `excludeFromReport` is true are treated the same way. Rejected alternative:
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

The `ID` column is the row identity, stored on the transaction as `externalId` (D18); a
repeated import adds nothing. `Category`, `Account` and `Event` are matched by name against
existing records owned by the caller; unresolved rows are reported with their row number.
Rejected alternatives: auto-creating missing categories/wallets (typos fork the category
tree) and silently skipping rows (hides broken exports).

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

Creating a second budget whose active date range overlaps an existing budget for the same
category, wallet scope and `budgetPeriod` is rejected 409; a successor budget with a
non-overlapping range is allowed (D19). `Budget` has no activation state.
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

### D17. One base reporting currency; the rate is base per unit

All aggregates (reports, budgets, event totals) are expressed in one base reporting currency
named by server config `REPORTING_CURRENCY` (default `VND`). `Currency.exchangeRate` is the
number of base-currency units per one unit of that currency, so the base currency's rate is
1. A transaction without `currencyCode` inherits its wallet's `currencyCode`; the server
snapshots the matching Currency row's rate at creation and rejects with 400 a `currencyCode`
that has no catalogue record. An update that changes `currencyCode` re-stamps the rate; a
client-supplied `exchangeRate` is ignored.
Rejected alternative: a per-user reporting currency — it adds a user preference and a second
rate dimension the owner's single-currency use does not need.

### D18. Transaction `externalId` carries CSV identity; import infers type from sign

`Transaction` gains an optional `externalId` (max 64 chars), unique per owner, storing the
Money Lover CSV `ID`. Export emits `externalId` when set and the transaction's hex `_id`
otherwise; import stores a row's `ID` as `externalId` for the caller and skips any row whose
`ID` equals an `externalId` the caller already owns. Name resolution for `Category`,
`Account` and `Event` searches only the caller's own records and creates none. Import sets
`transactionType` from the amount sign: negative → `EXPENSE`, positive → `INCOME`.
Rejected alternative: keying idempotency on the Mongo `_id` — the owner's export IDs are
Money Lover's, not ours, so re-importing the same export would duplicate every row.

### D19. Budget uniqueness is by overlapping date range

A budget's active range is `[startDate, endDate]` for `CUSTOM`, or derived from `startDate`:
one week for `WEEKLY`, one month for `MONTHLY`, one year for `YEARLY` (the earlier "one day
for `WEEKLY`" text was a typo). Creating a budget whose active range overlaps an existing
budget with the same category, wallet scope (absent = all wallets) and `budgetPeriod` is
rejected with 409; a successor budget with a non-overlapping range is allowed. `Budget` has
no activation state.
Rejected alternative: unique per combination forever — it would forbid next month's budget
for the same category.

### D20. Recurring evaluation catches up in Asia/Ho_Chi_Minh

"Today" for recurring evaluation is the date in `Asia/Ho_Chi_Minh` (consistent with D12).
For each active rule, evaluation repeats while `nextRunDate` is on or before today: create
the transaction dated that due date, then advance `nextRunDate` by `intervalCount ×
frequency`. A rule evaluated months late therefore creates one transaction per missed due
date; a paused rule (`active=false`) creates nothing.
Rejected alternative: advancing `nextRunDate` once per evaluation regardless of how many
periods are due — a monthly bill evaluated two months late would silently lose a month.

### D21. Named endpoints for new operations

- `GET /api/reports/monthly?period=YYYY-MM`
- `GET /api/transactions/export` (CSV response)
- `POST /api/transactions/import` (CSV request body; returns created, skipped and unresolved
  rows with row numbers)
- `POST /api/transactions/transfer` (body: `fromWalletId`, `toWalletId`, positive `amount`,
  `transactionDate`, optional `note` and `excludeReport`; creates the two paired legs)
- `POST /api/recurring-transactions/evaluate` (explicit trigger; rule listing evaluates too)

Rejected alternative: overloading the generated CRUD paths for these operations — separate
routes keep the generated entity contract untouched.

### D22. Archived rows are included only on request

Wallet and category listings hide `archived` rows by default and include them when
`includeArchived=true` is passed. The generic `sort` parameter remains available for explicit
ordering.
Rejected alternative: a separate archived endpoint — one filter flag keeps the generated
listing shape.

### D23. Currency catalogue is read-open, admin-written

Reading `/api/currencies` requires `ROLE_USER`; creating, updating or deleting a currency
requires `ROLE_ADMIN`, since the catalogue and its rates are shared by every account. A
duplicate `code` returns 409.
Rejected alternative: letting any `ROLE_USER` edit currencies — one user's rate edit changes
what every other user's new transactions snapshot.

### D24. Wallet initial balance may be negative; credit-card terms are informational

`initialBalance` accepts any number (the JDL `min(0)` constraint is relaxed) so a credit-card
wallet or overdrawn account can start with debt. `creditLimit`, `statementDay` and
`paymentDueDay` are validated and stored but drive no statement or due-date computation in
this change set.
Rejected alternative: negating the sign of credit-card balances — the signed ledger already
represents debt as a negative balance.

### D25. TRANSFER categories stay but cannot be linked

A `TRANSFER` category remains an allowed `categoryType` for Money Lover compatibility, but
transactions may link only `EXPENSE`/`INCOME` categories matching their own type, and
transfer legs carry no category.
Rejected alternative: removing the value from `categoryType` — it would diverge from the
Money Lover model the JDL mirrors.

### D26. Issued tokens survive user deletion until expiry

Deleting a user prevents future sign-in, but tokens already issued stay valid until their
expiry time; this change set adds no revocation list.
Rejected alternative: a token denylist checked on every request — extra state and a lookup on
the hot path for a learning build with no threat model requiring it.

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

## Follow-up contract round (2026-12-30)

After review of PR #1, the owner accepted the advisor's recommendations closing the
contract gaps that blocked implementation. Each line is carried by the delta named.

| Question | Answer | Carried by |
|---|---|---|
| Q10 reporting currency and rate direction | one configured base currency, `exchangeRate` = base per unit | D17, `currency-management` — Base reporting currency; Exchange rate is snapshotted at transaction creation; Transaction currency resolution |
| Q11 CSV row identity and type | `Transaction.externalId`, sign-inferred type, caller-scoped name resolution | D18, `transaction-import-export` — CSV import is idempotent by ID; CSV import name resolution |
| Q12 budget period and uniqueness | `WEEKLY` = one week; 409 on overlapping range for same category/scope/period | D19, `budget-management` — Budget period bounds; One active budget per category |
| Q13 recurring catch-up and "today" | catch up each missed due date in `Asia/Ho_Chi_Minh` | D20, `recurring-transactions` — Due rule materialises a transaction |
| Q14 routes for new operations | five named routes (D21) | D21, `reporting` — Report period selection; `transaction-tracking` — Transfer legs are paired; `transaction-import-export` — CSV export format; `recurring-transactions` — Evaluation triggers |
| Q15 archive filter | `includeArchived=true` query flag | D22, `wallet-management` — Archived wallets keep history; `category-management` — Archived categories keep history |
| Q16 currency writes | `ROLE_ADMIN`; duplicate code 409 | D23, `currency-management` — Currency catalogue writes require an administrator; `user-access-control` — Role-gated entity endpoints |
| Q17 wallet initial balance | negative allowed; credit-card terms informational | D24, `wallet-management` — Wallet balance derived from transactions; Credit-card terms |
| Q18 residual calls | TRANSFER category kept but unlinkable; tokens survive user delete until expiry | D25, `category-management` — Category identity and type; D26, `user-access-control` — JWT authentication |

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
| D17 base reporting currency + rate direction | `currency-management` — Base reporting currency; Exchange rate is snapshotted at transaction creation; Transaction currency resolution; `reporting` — Monthly income and expense summary |
| D18 `externalId` + sign-inferred import type | `transaction-tracking` — Transaction fields; `transaction-import-export` — CSV export format; CSV import is idempotent by ID |
| D19 budget overlap uniqueness | `budget-management` — One active budget per category; Budget period bounds |
| D20 recurring catch-up in UTC+7 | `recurring-transactions` — Due rule materialises a transaction |
| D21 named routes | `reporting` — Report period selection; `transaction-tracking` — Transfer legs are paired; `transaction-import-export` — CSV export format; `recurring-transactions` — Evaluation triggers |
| D22 `includeArchived` filter | `wallet-management` — Archived wallets keep history; `category-management` — Archived categories keep history |
| D23 admin-only currency writes | `currency-management` — Currency catalogue writes require an administrator; `user-access-control` — Role-gated entity endpoints |
| D24 negative initial balance, informational credit terms | `wallet-management` — Wallet balance derived from transactions; Credit-card terms |
| D25 TRANSFER category kept | `category-management` — Category identity and type |
| D26 tokens survive user deletion | `user-access-control` — JWT authentication; `multi-user-management` — Deleting a user removes owned records |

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
  cannot send one, and an update that changes `currencyCode` re-stamps the rate.
- **CSV transfer rows**: the nine-column export has no type column, so a transfer leg
  round-trips as `EXPENSE`/`INCOME` until a real export sample defines how Money Lover
  encodes transfers. Mitigation: keep transfer legs' signed amounts and empty `Category` on
  export; defer transfer re-pairing on import (Open question 2).
- **Catch-up burst on late recurring evaluation**: a long-overdue active rule creates one
  transaction per missed due date in a single evaluation. Mitigation: the loop advances
  `nextRunDate` before each insert and is bounded by the due dates since `nextRunDate`.
- **External ID collision**: two imports could claim the same `ID` for one owner.
  Mitigation: unique index on `(owner_id, external_id)` and skip on conflict.

## Open questions

1. ~~Which currency is the reporting currency and where is it configured?~~ Resolved by D17:
   one configured base currency (`REPORTING_CURRENCY`, default `VND`).
2. What does a transfer row look like in a real Money Lover CSV export? The header has no
   type column, so until the owner provides one sanitized sample row, export writes each leg
   with its signed amount and empty `Category` and import treats every row as `EXPENSE`
   (negative) or `INCOME` (positive); transfer re-pairing on import is deferred.
3. Is the React client UI part of the first implementation? This change set is API-only;
   UI requirements need a separate delta spec once the API contract is implemented.
