## Purpose

Management screens for wallets, categories and the currency catalogue: derived balances,
credit-card terms, archive state, ordering, icons and colours, and admin currency rates.

## ADDED Requirements

### Requirement: Wallet list with derived balances

The wallet screen SHALL list the caller's wallets with name, type, currency, derived `currentBalance`, and badges for archived and excluded-from-report, hiding archived wallets unless `includeArchived` is enabled; a create action opens the wallet form.

#### Scenario: Balances come from the API
- **WHEN** the wallet list loads
- **THEN** each wallet card shows the `currentBalance` returned by the API and not a client-computed value

#### Scenario: Archived wallets toggle
- **WHEN** an archived wallet exists and the user enables "Show archived"
- **THEN** the request includes `includeArchived=true` and the wallet appears with an archived badge

### Requirement: Wallet create and edit form

The wallet form SHALL collect name, `walletType` (CASH, BANK, CREDIT_CARD, SAVINGS, E_WALLET), `currencyCode` from the catalogue, `initialBalance` on create (negative allowed), optional icon and colour, `excludeFromReport` and `archived`. Credit-card fields (`creditLimit`, `statementDay`, `paymentDueDay`) SHALL show and validate only for `CREDIT_CARD`. Server errors SHALL be shown inline.

#### Scenario: Credit-card fields appear conditionally
- **WHEN** the user selects `CREDIT_CARD`
- **THEN** credit limit, statement day and payment due day fields appear and validate 0+ and 1–31
- **WHEN** the user selects `CASH`
- **THEN** those three fields are hidden and not submitted

#### Scenario: Negative initial balance accepted
- **WHEN** the user creates a credit-card wallet with initial balance −500000
- **THEN** the wallet is saved and its balance reads −500000

#### Scenario: Unknown type is prevented in the UI
- **WHEN** the user opens the type selector
- **THEN** only the five allowed wallet types are offered

### Requirement: Archive and unarchive a wallet

The wallet list SHALL offer archive and unarchive actions; archiving SHALL set `archived` true through the API, and the wallet's transactions SHALL stay readable.

#### Scenario: Archive hides the wallet by default
- **WHEN** the user archives a wallet
- **THEN** it leaves the default listing and remains visible with "Show archived"

### Requirement: Category list grouped and ordered

The category screen SHALL show the caller's categories grouped by `categoryType` and ordered by `sortOrder` then name as the API returns them, hiding archived categories unless `includeArchived` is enabled.

#### Scenario: Categories grouped by type
- **WHEN** the category screen loads
- **THEN** `EXPENSE` and `INCOME` categories are shown in separate groups in API order

#### Scenario: Archived category hidden then shown
- **WHEN** a category is archived
- **THEN** it is hidden by default and appears with an archived badge when `includeArchived` is enabled

### Requirement: Category create and edit form

The category form SHALL collect name, `categoryType` (EXPENSE, INCOME, TRANSFER), optional icon and colour from the design system, optional `sortOrder` and `archived`; it SHALL explain that TRANSFER categories cannot be linked to transactions. Empty or unknown values SHALL show inline errors.

#### Scenario: Expense category created
- **WHEN** the user creates "Bia" as an `EXPENSE` category with an icon and colour
- **THEN** the category is saved and appears in the expense group with its icon and colour

#### Scenario: Transfer type is explained
- **WHEN** the user selects `TRANSFER` in the type selector
- **THEN** a note explains that transfer legs carry no category and TRANSFER categories are not selectable on transactions

### Requirement: Currency catalogue screen

The currency screen SHALL list codes, names, symbols, `decimalPlaces`, `exchangeRate` (labelled as base-currency units per one unit), `active` state and mark the base reporting currency. `ROLE_ADMIN` users SHALL be able to create, edit and delete currencies; `ROLE_USER` users who are not admins SHALL see the catalogue read-only with no write controls.

#### Scenario: Non-admin sees read-only catalogue
- **WHEN** a caller holding only `ROLE_USER` opens the currency screen
- **THEN** the catalogue is visible and no create, edit or delete control is rendered

#### Scenario: Admin creates a currency and sees duplicate conflict
- **WHEN** an admin creates a currency with a code that already exists
- **THEN** the server's 409 message naming the code is shown and the form keeps its values

#### Scenario: Base currency is marked
- **WHEN** the currency screen loads
- **THEN** the currency matching the report's base `currencyCode` is marked as the reporting currency
