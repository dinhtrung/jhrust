## Purpose

The Money Lover CSV exchange screens: downloading the ledger export and importing an export
file with a clear report of created, skipped and unresolved rows.

## ADDED Requirements

### Requirement: CSV export download

The exchange screen SHALL offer an export action that downloads the Money Lover CSV from `GET /api/transactions/export` as a file whose name ends in `.csv`, and SHALL report a failure without navigating away if the request fails.

#### Scenario: Export downloads a CSV file
- **WHEN** the user triggers export
- **THEN** a `.csv` download starts and its first line is `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`

#### Scenario: Export failure is reported
- **WHEN** the export request fails
- **THEN** an error message is shown on the screen and the user stays on the exchange screen

### Requirement: CSV import upload and header validation

The exchange screen SHALL accept a `.csv` file chosen or dropped by the user and submit it to `POST /api/transactions/import`. A rejected header SHALL show the server's error naming the missing column and SHALL state that no rows were created.

#### Scenario: Wrong header surfaces the missing column
- **WHEN** the user imports a file whose header lacks `Exclude Report`
- **THEN** the screen shows the error naming that column and states that no transactions were created

#### Scenario: Non-CSV file is refused before upload
- **WHEN** the user selects a file that is not a `.csv`
- **THEN** the screen explains the file must be a Money Lover CSV and does not call the API

### Requirement: Import result report

After an import the screen SHALL show the number of transactions created, the number of rows skipped as already present, and the unresolved rows with their row numbers and reasons; unresolved rows SHALL remain visible until the user dismisses the report or starts another import.

#### Scenario: Resolved and skipped rows summarised
- **WHEN** an import creates 10 rows, skips 2 existing IDs and leaves 1 unresolved row 7
- **THEN** the result shows created 10, skipped 2 and row 7 with its reason

#### Scenario: Second import of the same file adds nothing
- **WHEN** the user imports the same file again
- **THEN** the result reports every row as already present and created is 0

### Requirement: Import safety and confirmation

Import SHALL require explicit confirmation naming the chosen file, SHALL disable the import action while the request runs, and SHALL return the user to sign-in on 401.

#### Scenario: Confirmation names the file
- **WHEN** the user selects `moneylover-export.csv`
- **THEN** the confirmation names that file and no import request is sent until confirmed

#### Scenario: Double submit prevented
- **WHEN** the import request is in flight
- **THEN** the import button is disabled and only one request is sent
