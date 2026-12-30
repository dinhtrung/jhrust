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

## Still open

1. Which currency is the reporting currency and where is it configured? Assumed a single
   configured currency (`VND`) — see `design.md` Open questions.
