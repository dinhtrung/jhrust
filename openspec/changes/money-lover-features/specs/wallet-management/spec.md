## Purpose

Money-holding accounts — cash, bank account, credit card, savings, e-wallet — with their balances, currency, credit-card terms, archive state and report-exclusion behaviour.

## ADDED Requirements

### Requirement: Wallet identity and type

A wallet SHALL carry a required `name` (1–100 chars), a required `walletType` drawn from `CASH`, `BANK`, `CREDIT_CARD`, `SAVINGS`, `E_WALLET`, a required three-letter `currencyCode`, and required boolean `excludeFromReport` and `archived` flags.

#### Scenario: Creating a wallet of each allowed type
- **WHEN** a wallet is created with `walletType` `CREDIT_CARD` (or any of the five allowed values), a 1–100 char name and a three-letter currency code
- **THEN** the wallet is stored and returned with that type, currency code and both boolean flags

#### Scenario: Unknown wallet type is rejected
- **WHEN** a wallet is created with a `walletType` outside the five allowed values
- **THEN** the create request is rejected with a 400 validation error and no wallet is stored

### Requirement: Wallet balance derived from transactions

A wallet SHALL record an `initialBalance` at creation (any number; negative allowed for credit-card or overdrawn accounts); `currentBalance` SHALL be computed on read from `initialBalance` plus the net signed sum of the wallet's transactions, never kept as a stored counter, so creating, updating or deleting a transaction changes the balance without writing the wallet.

#### Scenario: New wallet balance equals initial balance
- **WHEN** a wallet is created with `initialBalance` 1000 and has no transactions
- **THEN** `currentBalance` is 1000

#### Scenario: Negative initial balance allowed
- **WHEN** a credit-card wallet is created with `initialBalance` −500000
- **THEN** it is stored and `currentBalance` reads −500000

#### Scenario: Expense reduces the wallet balance
- **WHEN** an expense transaction of amount −100 is recorded against a wallet with `initialBalance` 1000
- **THEN** the wallet's `currentBalance` reads 900

#### Scenario: Deleting a transaction restores the balance
- **WHEN** the −100 expense is deleted
- **THEN** `currentBalance` reads 1000 again

#### Scenario: Concurrent writes do not lose a balance movement
- **WHEN** two transactions of −50 and −25 for the same wallet are saved concurrently
- **THEN** `currentBalance` reads 925

### Requirement: Credit-card terms

A wallet MAY carry `creditLimit` (≥ 0), `statementDay` (1–31) and `paymentDueDay` (1–31); all three SHALL be range-validated on create and update and stored for `CREDIT_CARD` wallets; no statement or due-date computation is required in this change set.

#### Scenario: Statement day out of range is rejected
- **WHEN** a wallet is created with `statementDay` 32
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Terms stored on a credit card wallet
- **WHEN** a `CREDIT_CARD` wallet is created with `creditLimit` 50000000, `statementDay` 15 and `paymentDueDay` 25
- **THEN** the wallet is returned with those three values

### Requirement: Archived wallets keep history

Archiving a wallet SHALL set `archived` true; archived wallets SHALL be excluded from default wallet listings and wallet pickers unless `includeArchived=true` is passed to `GET /api/wallets`, while their transactions and historical reports remain readable.

#### Scenario: Archived wallet hidden from default list
- **WHEN** a wallet is archived and `GET /api/wallets` is called without `includeArchived=true`
- **THEN** the archived wallet is absent from the listing

#### Scenario: Archived wallet listed on request
- **WHEN** a wallet is archived and `GET /api/wallets?includeArchived=true` is called
- **THEN** the archived wallet is present in the listing

#### Scenario: Archived wallet history still readable
- **WHEN** a transaction belongs to an archived wallet
- **THEN** the transaction is still returned by the transaction endpoints and still counted in past-period reports

### Requirement: Wallet exclusion from reports

When a wallet's `excludeFromReport` is true, its transactions SHALL NOT count in income/expense report aggregates, category breakdowns, budgets or event totals, while its ledger rows remain visible and its `currentBalance` still moves.

#### Scenario: Excluded wallet omitted from report totals
- **WHEN** a transaction of −100 is recorded on a wallet with `excludeFromReport` true
- **THEN** the month's total expense does not include the 100 and the wallet's `currentBalance` is still reduced by 100
