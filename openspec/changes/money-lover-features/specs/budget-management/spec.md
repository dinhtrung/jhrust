## Purpose

Per-category spending budgets with a period, an optional wallet scope, progress tracking and an alert threshold.

## ADDED Requirements

### Requirement: Budget definition

A budget SHALL carry a required `name` (1–100 chars), a required `amount` (≥ 0), a required `budgetPeriod` in `MONTHLY`, `WEEKLY`, `YEARLY`, `CUSTOM`, a required `startDate`, an optional `endDate`, an optional `alertThresholdPercent` (0–100), a required boolean `notifyEnabled`, a required category reference and an optional wallet reference.

#### Scenario: Monthly category budget created
- **WHEN** a budget is created for category "Bia" with amount 2000000, `budgetPeriod` `MONTHLY`, `startDate` 2027-01-01, `alertThresholdPercent` 80 and `notifyEnabled` true
- **THEN** it is stored and returned with those values

#### Scenario: Category is mandatory
- **WHEN** a budget is submitted without a category reference
- **THEN** the request is rejected with a 400 validation error

### Requirement: Budgets are per category

A budget SHALL bind to exactly one category and SHALL NOT aggregate several categories into a wallet-level envelope; the optional wallet reference only narrows the transactions counted toward that category's budget.

#### Scenario: Budget with no wallet counts the whole category
- **WHEN** a monthly budget on "Bia" has no wallet reference
- **THEN** its progress counts every expense in "Bia" regardless of wallet

#### Scenario: Budget with wallet counts only that wallet
- **WHEN** a monthly budget on "Bia" references wallet A
- **THEN** its progress counts only expense transactions in "Bia" made from wallet A

### Requirement: Budget period bounds

For `CUSTOM` budgets `endDate` SHALL be required and SHALL be on or after `startDate`; for the other periods the active range SHALL be derived from `startDate` (one week for `WEEKLY`, one month for `MONTHLY`, one year for `YEARLY`).

#### Scenario: Custom budget without end date rejected
- **WHEN** a budget is created with `budgetPeriod` `CUSTOM` and no `endDate`
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Custom budget with end date before start rejected
- **WHEN** a `CUSTOM` budget has `endDate` earlier than `startDate`
- **THEN** the request is rejected with a 400 validation error

### Requirement: Budget progress and alert threshold

Budget spent SHALL be the sum of absolute amounts of `EXPENSE` transactions in the budget's category (and wallet when set) dated within the active period, excluding `excludeReport` true rows, transfer legs and transactions on wallets with `excludeFromReport` true, with each amount converted to the base reporting currency using the transaction's stored `exchangeRate`; when spent reaches `alertThresholdPercent` of `amount` while `notifyEnabled` is true the budget SHALL be reported as alerted.

#### Scenario: Excluded transactions do not count toward a budget
- **WHEN** a budget on "Bia" is 2000000 and the month has a 500000 "Bia" transaction flagged `excludeReport` true
- **THEN** spent stays 0 and the budget is not alerted

#### Scenario: Alert fires at the threshold
- **WHEN** the threshold is 80 percent of 2000000 and spent reaches 1600000
- **THEN** the budget is reported as alerted

#### Scenario: Under threshold stays quiet
- **WHEN** spent is 1500000 against the same budget
- **THEN** the budget is reported as not alerted

### Requirement: One active budget per category

A budget's active range SHALL start at `startDate` and end at `endDate` inclusive for `CUSTOM`, or at the day before the next derived start otherwise. A budget SHALL be unique per category, wallet scope (absent = all wallets) and `budgetPeriod` over its active range: an overlapping second budget SHALL be rejected with 409; a non-overlapping successor SHALL be allowed.

#### Scenario: Duplicate monthly budget rejected
- **WHEN** a `MONTHLY` budget on "Bia" with no wallet scope starts 2027-01-01 and another `MONTHLY` budget on "Bia" with no wallet scope starts 2027-01-15
- **THEN** the server returns 409 and the second budget is not stored

#### Scenario: Different wallet scope allows a second budget
- **WHEN** a budget on "Bia" scoped to wallet A exists and a budget on "Bia" with no wallet scope is created
- **THEN** the new budget is created

#### Scenario: Next period budget allowed
- **WHEN** a `MONTHLY` budget on "Bia" starts 2027-01-01 and a new `MONTHLY` budget on "Bia" starts 2027-02-01
- **THEN** the new budget is created
