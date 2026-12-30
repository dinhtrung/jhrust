## Purpose

The Money Lover CSV exchange format — exporting the ledger for analysis and importing an exported file back — using the exact nine-column header the owner's exports carry.

## ADDED Requirements

### Requirement: CSV export format

Export SHALL be served by `GET /api/transactions/export` with the header `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`, ordered by `transactionDate` ascending; amount is a signed integer, date `DD/MM/YYYY`, `Account` the wallet name, `Exclude Report` `True`/`False`, and `ID` the transaction's `externalId` or hex `_id`. Transfer legs export with empty `Category`.

#### Scenario: Header matches the Money Lover export
- **WHEN** `GET /api/transactions/export` is called
- **THEN** the first line is exactly `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`

#### Scenario: Exported ID prefers the stored external ID
- **WHEN** a transaction has `externalId` `abc123` and another has none
- **THEN** the first row's `ID` is `abc123` and the second row's `ID` is that transaction's hex `_id`

#### Scenario: Row values use the Money Lover spellings
- **WHEN** a −50000 expense on wallet "Tiền mặt" dated 2026-12-10 with no note/event is exported
- **THEN** its row has an empty Note and Event, amount `-50000`, Account `Tiền mặt`, Date `10/12/2026` and Exclude Report `False`

#### Scenario: Notes containing commas and quotes survive round-trip
- **WHEN** a transaction note contains a comma or a double quote
- **THEN** the field is quoted per CSV rules and parses back to the original note

### Requirement: CSV import header validation

Import SHALL be served by `POST /api/transactions/import`. It SHALL require the nine-column header in the exact order of `transaction-export-format`; a file with a different header SHALL be rejected before any row is written.

#### Scenario: Wrong header rejected
- **WHEN** a file is imported whose header lacks the `Exclude Report` column
- **THEN** the import is refused with an error naming the missing column and no transaction is created

### Requirement: CSV import name resolution

Import SHALL map `Category`, `Account` and `Event` by name among the caller's own records only and SHALL NOT create missing records; unresolved rows SHALL be reported with their row number and skipped. Created transactions are owned by the caller; `transactionType` comes from the amount sign; `Exclude Report` parses `True`/`False`.

#### Scenario: Unknown account reported with row number
- **WHEN** a row names account "Ví lạ" that does not exist
- **THEN** the import reports that row's number and reason and creates no transaction for it

#### Scenario: Known names create the transaction
- **WHEN** a row names the caller's existing category "Bia" and existing wallet "Tiền mặt"
- **THEN** the transaction is created with those references and the date parsed from `DD/MM/YYYY`

#### Scenario: Names resolve only among the caller's records
- **WHEN** user B imports a row naming wallet "Tiền mặt" that exists only under user A
- **THEN** the row is reported unresolved and no transaction is created

#### Scenario: Type is inferred from the amount sign
- **WHEN** a row has amount `-50000` and another has amount `200000`
- **THEN** the first creates an `EXPENSE` and the second an `INCOME`

### Requirement: CSV import is idempotent by ID

Import SHALL store the `ID` column as the transaction's `externalId`, unique per owner, and SHALL use it as identity: a row whose `ID` matches an `externalId` the caller already owns SHALL be skipped without creating a duplicate, so re-importing the same export changes nothing.

#### Scenario: Second import of the same file adds nothing
- **WHEN** the same export file is imported twice
- **THEN** the second import reports every row as already present and the transaction count is unchanged
