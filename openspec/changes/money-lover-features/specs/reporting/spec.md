## Purpose

Read-only summaries over the ledger: monthly income and expense totals, category breakdown, net cash flow, and the separate section for report-excluded (loan/debt) transactions.

## ADDED Requirements

### Requirement: Monthly income and expense summary

For a calendar month the report SHALL return total income as the sum of positive non-excluded, non-transfer transactions, total expense as the absolute sum of negative non-excluded, non-transfer transactions, and net cash flow as income minus expense. Amounts SHALL be expressed in the base reporting currency (see `currency-management`), each transaction converted with its stored `exchangeRate`.

#### Scenario: Simple month totals
- **WHEN** a month contains +2000000 income and −1500000 expense (all included, none transfer)
- **THEN** the report returns income 2000000, expense 1500000 and net 500000

#### Scenario: Cross-currency totals convert at the stored rate
- **WHEN** a month has a −100 USD expense with stored `exchangeRate` 25000 and a −50000 VND expense
- **THEN** total expense is 2550000 in the base currency

#### Scenario: Excluded transactions omitted
- **WHEN** the month also contains a +10000000 loan flagged `excludeReport` true
- **THEN** income stays 2000000 and the loan appears only in the excluded section

#### Scenario: Transfer legs omitted
- **WHEN** the month contains a 5000000 transfer between two of the user's wallets
- **THEN** neither income nor expense changes

#### Scenario: Transactions on excluded wallets omitted
- **WHEN** a −300000 expense sits on a wallet whose `excludeFromReport` is true
- **THEN** total expense does not include it

### Requirement: Category breakdown

The report SHALL break a period's spending down by category with, per category, the total amount, the number of transactions and the average per transaction, ordered by total amount descending; only `EXPENSE` transactions included in the report contribute, each converted with its stored `exchangeRate` into the base reporting currency.

#### Scenario: Breakdown includes count and average
- **WHEN** "Bia" has three expenses of −200000, −300000 and −500000
- **THEN** its row shows total 1000000, count 3 and average 333333.33

#### Scenario: Categories sorted by total
- **WHEN** "Bia" totals 1000000 and "Cà phê" totals 400000
- **THEN** "Bia" appears before "Cà phê"

### Requirement: Excluded section

The report SHALL return report-excluded transactions (`excludeReport` true) in their own section with total inflow and total outflow converted with each transaction's stored `exchangeRate`, and they SHALL NOT appear in the income, expense or category totals.

#### Scenario: Loan inflow and repayment outflow
- **WHEN** a month has a +10000000 loan and a −2000000 repayment both flagged `excludeReport` true
- **THEN** the excluded section reports inflow 10000000 and outflow 2000000

### Requirement: Report period selection

Reports SHALL be served by `GET /api/reports/monthly`. The optional `period` query parameter SHALL be `YYYY-MM`; a request without a period SHALL default to the current calendar month in `Asia/Ho_Chi_Minh`; a malformed period SHALL be rejected with 400.

#### Scenario: Explicit month returned
- **WHEN** `GET /api/reports/monthly?period=2026-12` is requested
- **THEN** only transactions dated in December 2026 (Asia/Ho_Chi_Minh) are aggregated

#### Scenario: Malformed period rejected
- **WHEN** the period is requested as `2026-13`
- **THEN** the request is rejected with a 400 validation error

### Requirement: Month boundaries use Asia/Ho_Chi_Minh

A transaction SHALL belong to the calendar month of its `transactionDate` converted to `Asia/Ho_Chi_Minh` (UTC+7), so a UTC instant late in the day can fall in the next local month.

#### Scenario: Late UTC instant belongs to next local month
- **WHEN** a transaction has `transactionDate` 2026-12-31T17:30:00Z (00:30 on 2027-01-01 in UTC+7)
- **THEN** it is aggregated in January 2027, not December 2026
