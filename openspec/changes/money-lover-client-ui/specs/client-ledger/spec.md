## Purpose

The transaction ledger screens: filtered list, detail, create/edit/delete for expenses and
income, and the paired-leg transfer flow.

## ADDED Requirements

### Requirement: Transaction list with filters

The ledger SHALL list the caller's transactions with date, note, category, wallet, signed amount, type and exclude-report marker, using server paging (`page`, `size`, `sort`) and `X-Total-Count`. Filters for period, type, wallet, category, event, note search and excluded rows SHALL be sent to the server and kept in the URL so a filtered view survives reload and can be shared.

#### Scenario: Filter narrows the list and total
- **WHEN** the user filters the ledger to wallet "Tiền mặt" and type `EXPENSE`
- **THEN** the request carries the wallet and type filters, only matching rows render, and the total reflects the filtered count

#### Scenario: Filter survives reload
- **WHEN** the user reloads the page after setting December 2026 and category "Bia"
- **THEN** the ledger reopens with those filters applied

#### Scenario: Pagination and sorting
- **WHEN** the ledger has more rows than the page size and the user moves to the next page
- **THEN** the next page of rows loads and the total count stays visible

#### Scenario: Archived references are labelled
- **WHEN** a transaction references an archived wallet or category
- **THEN** the row shows that reference with an archived marker

### Requirement: Transaction detail

The transaction detail screen SHALL show the transaction's type, signed amount, currency, snapshotted exchange rate, date, note, category, wallet, event, exclude-report flag and audit fields; a missing or foreign-owned id SHALL show a not-found state.

#### Scenario: Detail shows snapshotted rate and audit fields
- **WHEN** a USD transaction with stored `exchangeRate` 25000 is opened
- **THEN** the detail shows `USD`, rate 25000 and its created/updated audit values

#### Scenario: Unknown id shows not found
- **WHEN** the user opens `/transactions/<id>` for a transaction that is not theirs
- **THEN** the screen shows a not-found state without leaking another user's data

### Requirement: Create and edit transaction form

The form SHALL collect type (`EXPENSE` or `INCOME`), a positive amount converted to the signed API value (expense negative, income positive), date (default today in `Asia/Ho_Chi_Minh`), wallet, optional category, optional event, note and `excludeReport`. The category picker SHALL offer only non-archived categories whose `categoryType` matches the chosen type; currency defaults to the wallet's currency and the exchange rate is read-only. Server validation errors SHALL be shown inline.

#### Scenario: Expense is saved negative
- **WHEN** the user saves an `EXPENSE` of 50000 on wallet "Tiền mặt"
- **THEN** the request sends amount −50000 and the ledger shows the new row

#### Scenario: Category picker filters by type
- **WHEN** the user picks type `EXPENSE`
- **THEN** only non-archived `EXPENSE` categories are offered and an `INCOME` category cannot be selected

#### Scenario: Server rejects a category mismatch
- **WHEN** the server responds 400 with a category-type message
- **THEN** the message is shown on the form and the entered values are kept

### Requirement: Transfer flow

The transfer form SHALL collect source wallet, destination wallet, positive amount, date, optional note and `excludeReport`, and SHALL call `POST /api/transactions/transfer`. Both resulting legs SHALL appear in the ledger as a paired transfer, and a rejected transfer (for example same source and destination wallet) SHALL show the server error.

#### Scenario: Transfer creates a visible pair
- **WHEN** the user transfers 500000 from wallet A to wallet B
- **THEN** the ledger shows a −500000 leg on wallet A and a +500000 leg on wallet B marked as a transfer

#### Scenario: Same wallet rejected
- **WHEN** the user picks wallet A as both source and destination and submits
- **THEN** the server error is shown and no transfer is created

#### Scenario: Transfer legs link to each other
- **WHEN** the user opens one transfer leg's detail
- **THEN** a link to the sibling leg and their shared transfer group is available

### Requirement: Delete transaction

Deleting a transaction SHALL ask for confirmation naming the transaction and amount, and on success SHALL remove the row and update the displayed total; cancelling SHALL change nothing.

#### Scenario: Confirmed delete removes the row
- **WHEN** the user confirms deleting a −50000 transaction
- **THEN** the row disappears, the total updates, and a success message is shown

#### Scenario: Cancel keeps the transaction
- **WHEN** the user dismisses the confirmation dialog
- **THEN** the transaction remains unchanged
