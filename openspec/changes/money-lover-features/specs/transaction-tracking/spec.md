## Purpose

The transaction ledger: entries with signed amounts, type, date, optional links to category, wallet, event and owner, paired transfer legs, the Exclude Report flag, pagination and owner-scoped CRUD.

## ADDED Requirements

### Requirement: Transaction fields

A transaction SHALL carry required signed `amount`, `transactionDate`, `transactionType` (`EXPENSE`/`INCOME`/`TRANSFER`) and `excludeReport`; optional `note`, `currencyCode` (absent → the wallet's), server-snapshotted `exchangeRate`, `externalId` (max 64, unique per owner, the Money Lover CSV `ID`), `transferGroupId` (max 36), and references to category, wallet, event and owner.

#### Scenario: Minimal expense transaction
- **WHEN** a transaction is created with `amount` −50000, `transactionDate` now, `transactionType` `EXPENSE` and `excludeReport` false
- **THEN** it is stored and returned with those values and null optional references

#### Scenario: Missing required field is rejected
- **WHEN** a transaction is created without `amount` or without `transactionDate`
- **THEN** the request is rejected with a 400 validation error

### Requirement: Signed amount convention

`amount` SHALL be negative when money leaves the wallet and positive when money enters it; `amount` SHALL NOT be 0; `transactionType` `EXPENSE` SHALL have `amount < 0` and `INCOME` SHALL have `amount > 0`; the export format uses the same sign convention as the Money Lover CSV.

#### Scenario: Expense stored negative and income positive
- **WHEN** an `EXPENSE` of 50000 and an `INCOME` of 200000 are recorded
- **THEN** they are stored as −50000 and 200000 respectively

#### Scenario: Sign and type mismatch rejected
- **WHEN** a transaction is submitted as `EXPENSE` with a positive amount, or as `INCOME` with a negative amount
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Zero amount rejected
- **WHEN** a transaction is submitted with `amount` 0
- **THEN** the request is rejected with a 400 validation error

### Requirement: Transfer legs are paired

An internal transfer SHALL be created through `POST /api/transactions/transfer` with `fromWalletId`, `toWalletId`, a positive `amount`, `transactionDate` and optional `note` and `excludeReport`, and SHALL be stored as two transactions sharing one `transferGroupId`: a negative leg on the source wallet and a positive leg on the destination wallet; transfer legs SHALL NOT count as income or expense in reports.

#### Scenario: Transfer produces two legs with one group id
- **WHEN** a transfer of 500000 from wallet A to wallet B is recorded
- **THEN** two `TRANSFER` transactions exist with the same `transferGroupId`, amount −500000 on A and +500000 on B

#### Scenario: Transfer legs excluded from income and expense totals
- **WHEN** a month contains a 500000 transfer between two of the user's wallets
- **THEN** the month's total income and total expense are unchanged by the transfer

### Requirement: Exclude Report flag keeps rows out of aggregates

A transaction with `excludeReport` true SHALL remain in the ledger and in wallet balances, SHALL be excluded from income/expense totals and category breakdowns, and SHALL be reported in the separate excluded section.

#### Scenario: Excluded loan stays in ledger
- **WHEN** a loan of +10000000 is recorded with `excludeReport` true
- **THEN** the transaction is returned by the transaction list and does not change the month's total income

### Requirement: Transaction list pagination and sorting

`GET /api/transactions` SHALL accept `page` (0-based), `size` (default 20, capped at 100) and repeatable `sort=field,direction`; the response SHALL carry `X-Total-Count` with the number of matching transactions.

#### Scenario: Paged listing returns total header
- **WHEN** 45 transactions exist and the client requests page 0 with size 20
- **THEN** 20 transactions are returned and `X-Total-Count` is 45

#### Scenario: Size is capped at 100
- **WHEN** the client requests `size` 500
- **THEN** at most 100 transactions are returned

### Requirement: Transaction CRUD requires authentication

Transaction write and read endpoints SHALL require a valid bearer token; requests without a token SHALL receive 401, and authenticated callers without `ROLE_USER` SHALL receive 403.

#### Scenario: Anonymous request is refused
- **WHEN** `GET /api/transactions` is called without an Authorization header
- **THEN** the server responds 401
