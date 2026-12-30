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

### D6. Amounts are stored in their wallet's currency

A transaction keeps its own `currencyCode`; conversion for a report uses the currency's
`exchangeRate` at read time. Rejected alternative: storing a converted base amount on the
transaction — a later rate change would rewrite history.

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

## Decisions ledger

| Decision | Carried by |
|---|---|
| D1 seven JDL entities | `transaction-tracking` — Transaction fields |
| D2 validated string enums | `wallet-management` — Wallet identity and type; `category-management` — Category identity and type |
| D3 signed amounts | `transaction-tracking` — Signed amount convention |
| D4 paired transfer legs | `transaction-tracking` — Transfer legs are paired |
| D5 excludeReport scope | `transaction-tracking` — Exclude Report flag keeps rows out of aggregates; `reporting` — Monthly income and expense summary |
| D6 currency conversion at report time | `currency-management` — Exchange-rate conversion in reports |
| D7 one-category budgets | `budget-management` — Budgets are per category |
| D8 ownership + audit from token | `user-access-control` — Per-user ownership isolation; Audit fields |
| D9 idempotent CSV import | `transaction-import-export` — CSV import is idempotent by ID; CSV import name resolution |
| D10 isolated multi-user accounts | `multi-user-management` — Self-registration; Administrator user management; `user-access-control` — Per-user ownership isolation |

## Risks

- **Owner filter misses one entity**: a filtered service and an unfiltered one ship side by
  side. Mitigation: one ownership test per entity handler in the implementation.
- **Balance drift**: deriving `currentBalance` on every write is expensive. Mitigation: keep
  the stored field, update it inside the same write path and have a test that reconciles
  stored vs recomputed balance.
- **Month boundary in UTC vs Vietnam time**: a transaction at 00:30 local can fall in the
  previous month. Mitigation: month selection is an explicit open question; until answered the
  report uses the server date in UTC stored on the row.
- **Recurrence double-generation**: two evaluations of the same due rule create two
  transactions. Mitigation: advance `nextRunDate` before inserting and test the second run in
  the same day.

## Open questions

1. Category hierarchy (sub-categories such as "Ăn uống › Trưa") is a known Money Lover feature
   absent from `moneylover.jdl:37-44`. Add a `parent_id` self-reference or stay flat?
   Assumed flat until answered.
2. Can a category hold more than one active budget for the same period and wallet scope?
   Assumed one.
3. Are report month boundaries evaluated in `Asia/Ho_Chi_Minh` or UTC? Assumed UTC for now.
4. Should due recurring rules materialise on read, by a scheduled task, or by an explicit
   endpoint? Assumed on read plus an explicit trigger endpoint.
5. Which currency is the reporting currency and where is it configured? Assumed a single
   configured currency (`VND`).
6. Do multiple users ever share a wallet (Money Lover family plan), or is every account's
   ledger isolated? Assumed isolated until answered (D10).
7. When a user is deleted, what happens to their wallets and transactions? Assumed cascade
   delete of the owned records.
