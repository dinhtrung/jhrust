## Purpose

The monthly overview that is the signed-in landing screen: income, expense and net cash
flow, category breakdown, the report-excluded section, recent transactions and quick
actions.

## ADDED Requirements

### Requirement: Monthly summary

The dashboard SHALL default to the current calendar month in `Asia/Ho_Chi_Minh` and show total income, total expense and net cash flow from `GET /api/reports/monthly` in the base reporting currency. Changing the month SHALL refresh every dashboard widget to that period.

#### Scenario: Current month on load
- **WHEN** a signed-in user opens the dashboard on 2026-12-30
- **THEN** the dashboard requests the report for `2026-12` and shows its income, expense and net values

#### Scenario: Month change refreshes the dashboard
- **WHEN** the user selects 2026-11 in the month picker
- **THEN** the report is requested for `2026-11` and the totals, breakdown and excluded section update

#### Scenario: Transfers and excluded rows stay out of totals
- **WHEN** the month contains a transfer leg and an `excludeReport` true loan
- **THEN** income and expense match the report without those rows and the loan appears only in the excluded section

### Requirement: Category breakdown

The dashboard SHALL show the selected month's category breakdown ordered by total amount descending, each row showing category name, total, transaction count and average alongside an accessible visual comparison. Selecting a row SHALL open the ledger filtered to that month and category.

#### Scenario: Breakdown matches the report
- **WHEN** the report returns "Bia" with total 1000000, count 3 and average 333333.33
- **THEN** the "Bia" row shows those values and appears before categories with lower totals

#### Scenario: Row opens the filtered ledger
- **WHEN** the user selects the "Bia" row for 2026-12
- **THEN** the ledger opens filtered to December 2026 and category "Bia"

#### Scenario: Empty breakdown is explained
- **WHEN** the month has no included expenses
- **THEN** the breakdown area shows an empty state explaining there is no spending to break down

### Requirement: Excluded section

The dashboard SHALL show report-excluded `excludeReport` true transactions as their own section with total inflow and total outflow, clearly labelled as excluded from the income, expense and category totals.

#### Scenario: Loan and repayment shown as excluded
- **WHEN** the month has a +10000000 loan and a −2000000 repayment both flagged `excludeReport` true
- **THEN** the excluded section shows inflow 10000000 and outflow 2000000 while the summary totals exclude them

### Requirement: Recent transactions and quick actions

The dashboard SHALL offer primary actions to add a transaction and import a CSV, and list the selected month's most recent transactions with links to their details. A new account with no wallets SHALL see a guided empty state leading to create a wallet, a category and a first transaction.

#### Scenario: New account guided empty state
- **WHEN** a registered user with no wallets opens the dashboard
- **THEN** the dashboard shows a setup path to create a wallet, a category and a first transaction

#### Scenario: Recent transaction opens its detail
- **WHEN** the user selects a recent transaction on the dashboard
- **THEN** the transaction detail screen opens for that record
