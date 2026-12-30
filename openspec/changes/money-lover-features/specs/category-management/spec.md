## Purpose

Expense and income categories that transactions are classified under, with icon, colour, ordering and archive state.

## ADDED Requirements

### Requirement: Category identity and type

A category SHALL carry a required `name` (1–100 chars), a required `categoryType` in `EXPENSE`, `INCOME`, `TRANSFER`, an optional `icon` (max 60), an optional `color` (max 20), an optional `sortOrder` integer, and a required boolean `archived`. `TRANSFER` is accepted for Money Lover compatibility, but transactions may link only `EXPENSE` and `INCOME` categories (see Category type matches transaction type).

#### Scenario: Expense category created
- **WHEN** a category is created with name "Bia", `categoryType` `EXPENSE`, color and icon
- **THEN** it is stored and returned with those values

#### Scenario: Unknown category type rejected
- **WHEN** a category is created with a `categoryType` outside the three allowed values
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Empty category name rejected
- **WHEN** a category is created with an empty name
- **THEN** the request is rejected with a 400 validation error

### Requirement: Category type matches transaction type

A transaction SHALL only reference a category whose `categoryType` matches its `transactionType` (`EXPENSE` ↔ `EXPENSE`, `INCOME` ↔ `INCOME`); `TRANSFER` legs SHALL carry no category; a mismatched link SHALL be rejected.

#### Scenario: Expense transaction with income category rejected
- **WHEN** an `EXPENSE` transaction is submitted with a category whose `categoryType` is `INCOME`
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Transfer legs carry no category
- **WHEN** a transfer is recorded between two wallets
- **THEN** both legs have no category reference

### Requirement: Archived categories keep history

Archiving SHALL set `archived` true; archived categories SHALL be hidden from selection listings unless `includeArchived=true` is passed to `GET /api/categories`, while transactions that reference them remain readable and keep their category label in reports.

#### Scenario: Archived category hidden from picker
- **WHEN** a category is archived and `GET /api/categories` is called without `includeArchived=true`
- **THEN** the archived category is absent from the default listing

#### Scenario: Archived category listed on request
- **WHEN** a category is archived and `GET /api/categories?includeArchived=true` is called
- **THEN** the archived category is present in the listing

#### Scenario: Existing transactions still show the archived category
- **WHEN** a transaction references an archived category
- **THEN** reading the transaction returns that category reference and reports still attribute spend to it

### Requirement: Category ordering

Listing categories SHALL order by `sortOrder` ascending when present, falling back to `name` ascending; callers MAY override the order with the standard `sort` parameter.

#### Scenario: Default order follows sortOrder
- **WHEN** three categories have `sortOrder` 20, 10 and 30 and no `sort` parameter is given
- **THEN** the listing returns them in the order 10, 20, 30
