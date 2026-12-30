## Purpose

The Money Lover CSV exchange format — exporting the ledger for analysis and importing an exported file back — using the exact nine-column header the owner's exports carry.

## ADDED Requirements

### Requirement: CSV export format

The export SHALL emit the header `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`, one row per transaction, ordered by `transactionDate` ascending, with amount as a signed integer, date as `DD/MM/YYYY`, `Account` carrying the wallet name, and `Exclude Report` as `True` or `False`.

#### Scenario: Header matches the Money Lover export
- **WHEN** an export is produced
- **THEN** the first line is exactly `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`

#### Scenario: Row values use the Money Lover spellings
- **WHEN** a −50000 expense on wallet "Tiền mặt" dated 2026-12-10 with no note/event is exported
- **THEN** its row has an empty Note and Event, amount `-50000`, Account `Tiền mặt`, Date `10/12/2026` and Exclude Report `False`

#### Scenario: Notes containing commas and quotes survive round-trip
- **WHEN** a transaction note contains a comma or a double quote
- **THEN** the field is quoted per CSV rules and parses back to the original note

### Requirement: CSV import header validation

An import SHALL require the nine-column header in the exact order of `transaction-export-format`; a file with a different header SHALL be rejected before any row is written.

#### Scenario: Wrong header rejected
- **WHEN** a file is imported whose header lacks the `Exclude Report` column
- **THEN** the import is refused with an error naming the missing column and no transaction is created

### Requirement: CSV import name resolution

Import SHALL map `Category`, `Account` and `Event` values to existing records by name and SHALL NOT create missing categories, wallets or events; a row whose names do not resolve SHALL be reported with its row number and skipped, never silently dropped.

#### Scenario: Unknown account reported with row number
- **WHEN** a row names account "Ví lạ" that does not exist
- **THEN** the import reports that row's number and reason and creates no transaction for it

#### Scenario: Known names create the transaction
- **WHEN** a row names existing category "Bia" and existing wallet "Tiền mặt"
- **THEN** the transaction is created with those references and the date parsed from `DD/MM/YYYY`

### Requirement: CSV import is idempotent by ID

Import SHALL use the `ID` column as identity: a row whose `ID` matches an already-imported transaction SHALL be skipped without creating a duplicate, so re-importing the same export changes nothing.

#### Scenario: Second import of the same file adds nothing
- **WHEN** the same export file is imported twice
- **THEN** the second import reports every row as already present and the transaction count is unchanged
