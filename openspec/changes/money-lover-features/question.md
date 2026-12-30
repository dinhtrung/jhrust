# Decided (2026-12-30) — grill round closed

Owner answer, verbatim: **"yes to all"** — every recommendation in the round posted with
pull request #1 was accepted. Each answer is now a decision in `design.md` and a requirement
in the delta spec named below; the earlier option is kept only where the answer overturned it.

## 1. Sub-category hierarchy — DECIDED: flat categories

`Category` has no parent reference (`moneylover.jdl:37-44`); the clone keeps categories flat.
Money Lover's nested categories ("Ăn uống › Trưa") stay out of scope.
Decision: D11. Requirement: `category-management` — Category identity and type.
Option rejected: a `parent_id` self-reference.

## 2. Shared wallets vs isolated accounts — DECIDED: isolated accounts

Every account owns its own wallets and transactions; no sharing between users (model has one
`owner` reference on `Wallet`, `moneylover.jdl:84`).
Decision: D10. Requirement: `user-access-control` — Per-user ownership isolation.
Option rejected: a shared-wallet list / family plan (would need invite + membership model).

## 3. Deleting a user — DECIDED: cascade to owned records

Deleting a user also deletes every Wallet, Category, Event, Transaction, Budget and
RecurringTransaction owned by them; other users' records are untouched.
Decision: D16. Requirement: `multi-user-management` — Deleting a user removes owned records.
Earlier state: `delete_user` (`server/src/handlers/user.rs:410-422`) deleted only the user
document, leaving owned rows with a dangling `owner_id`.

## 4. Registration — DECIDED: open, activated immediately, `ROLE_USER`

`/api/register` is public (`server/src/main.rs:195-199`), `enableEmail` is false
(`.yo-rc.json:22`), and the account is created already activated
(`server/src/handlers/account.rs:300`).
Decision: D10. Requirement: `multi-user-management` — Self-registration.
Option rejected: admin-only or invite-based registration.

## 5. Report month boundary timezone — DECIDED: `Asia/Ho_Chi_Minh` (UTC+7)

A transaction belongs to the calendar month of its `transactionDate` converted to UTC+7.
Decision: D12. Requirement: `reporting` — Month boundaries use Asia/Ho_Chi_Minh.
Option rejected (earlier assumption): UTC boundaries.

## 6. Trigger for due recurring rules — DECIDED: on read + explicit trigger, idempotent

The rule list read and an explicit trigger operation share one idempotent evaluation, so a
rule due on a date creates at most one transaction for that date.
Decision: D13. Requirement: `recurring-transactions` — Evaluation triggers.
Option rejected: a background scheduler.

## 7. Exchange rate history — DECIDED: snapshot on the transaction at creation

The transaction stores the `exchangeRate` of its `currencyCode` at creation; reports convert
using that stored rate, so editing a currency rate no longer rewrites past reports.
**Reverses** the earlier D6 (convert at read time with the currency's current rate).
Decision: D6 (rewritten). Requirements: `currency-management` — Exchange rate is snapshotted
at transaction creation; `transaction-tracking` — Transaction fields (adds `exchangeRate`).

## 8. More than one budget per category — DECIDED: one active budget

Unique per category, wallet scope (absent = all wallets) and period; a second overlapping
budget is rejected with 409.
Decision: D14. Requirement: `budget-management` — One active budget per category.

## 9. Wallet `currentBalance` — DECIDED: derived on read

`currentBalance` is computed on read from `initialBalance` plus the net signed sum of the
wallet's transactions — not a stored counter maintained on every write.
**Reverses** the earlier spec text ("maintain `currentBalance` ... creating or deleting a
transaction SHALL update `currentBalance`").
Decision: D15. Requirement: `wallet-management` — Wallet balance derived from transactions.

# Follow-up contract round (2026-12-30)

After review of pull request #1, the owner accepted the advisor's recommendations closing the
contract gaps that blocked implementation. Each item is a decision in `design.md` and a
requirement in the delta spec named below.

## 10. Reporting currency — DECIDED: one configured base currency

One base reporting currency from server config `REPORTING_CURRENCY` (default `VND`);
`Currency.exchangeRate` is base units per one unit of that currency, so the base rate is 1;
a transaction without `currencyCode` inherits its wallet's currency and a missing currency
record is rejected 400. Reports, budgets and event totals convert with the transaction's
stored rate.
Decision: D17. Requirements: `currency-management` — Base reporting currency; Exchange rate
is snapshotted at transaction creation; Transaction currency resolution; `reporting` —
Monthly income and expense summary.

## 11. CSV row identity and type — DECIDED: `externalId` and sign-inferred type

`Transaction` gains an optional `externalId` (max 64, unique per owner) holding the Money
Lover CSV `ID`; export emits `externalId` or the hex `_id`; import skips rows whose `ID` the
caller already owns and resolves `Category`/`Account`/`Event` only among the caller's own
records. Import derives `transactionType` from the amount sign.
Decision: D18. Requirement: `transaction-import-export` — CSV export format; CSV import name
resolution; CSV import is idempotent by ID.
Option rejected: keying idempotency on the Mongo `_id`.

## 12. Budget period and uniqueness — DECIDED: WEEKLY is one week; overlap range

Corrected the `WEEKLY` active range from "one day" to one week. Uniqueness is per category,
wallet scope and `budgetPeriod` over overlapping active date ranges (409); non-overlapping
successor budgets are allowed. `Budget` has no activation state.
Decision: D19. Requirement: `budget-management` — Budget period bounds; One active budget per
category.
Option rejected: unique per combination forever.

## 13. Recurring catch-up and "today" — DECIDED: catch up in `Asia/Ho_Chi_Minh`

Evaluation compares `nextRunDate` to today in UTC+7 and repeats while due, creating one
transaction per missed due date and advancing `nextRunDate` each time.
Decision: D20. Requirement: `recurring-transactions` — Due rule materialises a transaction.
Option rejected: advancing once per evaluation and dropping missed periods.

## 14. Routes for new operations — DECIDED: five named routes

`GET /api/reports/monthly?period=YYYY-MM`, `GET /api/transactions/export`,
`POST /api/transactions/import`, `POST /api/transactions/transfer`,
`POST /api/recurring-transactions/evaluate`.
Decision: D21. Requirements: `reporting` — Report period selection; `transaction-tracking` —
Transfer legs are paired; `transaction-import-export` — CSV export format;
`recurring-transactions` — Evaluation triggers.

## 15. Archive filter — DECIDED: `includeArchived=true`

`GET /api/wallets` and `GET /api/categories` hide archived rows by default and include them
with `includeArchived=true`.
Decision: D22. Requirements: `wallet-management` — Archived wallets keep history;
`category-management` — Archived categories keep history.

## 16. Currency writes — DECIDED: `ROLE_ADMIN`; duplicate code 409

Reading currencies stays `ROLE_USER`; creating, updating or deleting a currency requires
`ROLE_ADMIN`. A duplicate `code` returns 409.
Decision: D23. Requirements: `currency-management` — Currency catalogue writes require an
administrator; `user-access-control` — Role-gated entity endpoints.

## 17. Wallet initial balance — DECIDED: negative allowed; credit-card terms informational

`initialBalance` accepts any number so credit-card or overdrawn wallets can start with debt;
`creditLimit`, `statementDay`, `paymentDueDay` are validated and stored only.
Decision: D24. Requirement: `wallet-management` — Wallet balance derived from transactions;
Credit-card terms.

## 18. Residual calls — DECIDED

`TRANSFER` categories stay allowed but transactions link only `EXPENSE`/`INCOME` categories
(D25, `category-management` — Category identity and type). Deleting a user stops new sign-in
while issued tokens stay valid until expiry (D26, `user-access-control` — JWT
authentication; `multi-user-management` — Deleting a user removes owned records).

## Still open

1. Transfer rows in a real Money Lover CSV export — needs one sanitized sample row; until
   then transfer legs export with empty `Category` and import treats rows by sign only
   (`design.md` Open questions 2).
2. React client UI scope — this change set is API-only (`design.md` Open questions 3).
