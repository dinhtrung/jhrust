## Purpose

The currency catalogue and the exchange rates used to express wallets and reports in one base reporting currency.

## ADDED Requirements

### Requirement: Currency catalogue

A currency SHALL carry a required 3-letter uppercase `code` (unique), a required `name` (max 100), an optional `symbol` (max 10), a required `decimalPlaces` (0–4), a required `exchangeRate` (≥ 0) and a required boolean `active`.

#### Scenario: VND entry created without decimals
- **WHEN** a currency is created with code `VND`, name "Vietnamese dong", `decimalPlaces` 0, `exchangeRate` 1 and `active` true
- **THEN** the currency is stored and returned with those values

#### Scenario: Duplicate code rejected
- **WHEN** a currency is created with a code that already exists
- **THEN** the request is rejected with a 409 conflict naming the code

#### Scenario: Code longer than three characters rejected
- **WHEN** a currency is created with code `VNDN`
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Negative exchange rate rejected
- **WHEN** a currency is created with an `exchangeRate` below 0
- **THEN** the request is rejected with a 400 validation error

### Requirement: Currency catalogue writes require an administrator

Reading `/api/currencies` SHALL require `ROLE_USER`; creating, updating and deleting a currency SHALL require `ROLE_ADMIN`, since the catalogue and its rates are shared by every account.

#### Scenario: Regular user cannot edit currencies
- **WHEN** a caller holding only `ROLE_USER` posts, updates or deletes a currency
- **THEN** the server responds 403 and the catalogue is unchanged

### Requirement: Base reporting currency

All report aggregation SHALL be expressed in one base reporting currency named by server config `REPORTING_CURRENCY` (default `VND`). `Currency.exchangeRate` SHALL be the number of base-currency units per one unit of that currency; the base currency's rate is 1.

#### Scenario: USD converts into the VND base
- **WHEN** `REPORTING_CURRENCY` is `VND`, USD has `exchangeRate` 25000 and VND has 1
- **THEN** a report expresses USD amounts in VND using that rate and leaves VND amounts unchanged

### Requirement: Exchange rate is snapshotted at transaction creation

A transaction SHALL store the `exchangeRate` of its `currencyCode` at creation, stamped by the server; report aggregation SHALL convert using that stored rate and never the currency's current rate, so editing a currency never rewrites past reports.

#### Scenario: Transaction takes the current rate at creation
- **WHEN** a 100 USD transaction is created while USD has `exchangeRate` 25000 against VND
- **THEN** the transaction stores `exchangeRate` 25000 and a VND report counts 2500000 for it

#### Scenario: Later rate change leaves past reports untouched
- **WHEN** USD's `exchangeRate` is later changed to 26000
- **THEN** the earlier transaction still converts at 25000 in its month's report

#### Scenario: Same-currency amount unchanged
- **WHEN** a VND transaction (rate 1) is aggregated into a VND report
- **THEN** its amount is used without conversion

### Requirement: Transaction currency resolution

When `currencyCode` is absent a transaction SHALL inherit its wallet's `currencyCode`; a `currencyCode` with no catalogue record SHALL be rejected with 400. A client-supplied `exchangeRate` SHALL be ignored, and an update that changes `currencyCode` SHALL re-stamp the rate.

#### Scenario: Absent currency inherits the wallet currency
- **WHEN** a transaction is created without `currencyCode` on a wallet whose `currencyCode` is `USD` (rate 25000)
- **THEN** the transaction stores `currencyCode` `USD` and `exchangeRate` 25000

#### Scenario: Unknown currency code rejected
- **WHEN** a transaction is created with `currencyCode` `XYZ` that has no catalogue record
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Client-supplied rate ignored
- **WHEN** a transaction is created with `exchangeRate` 1 in the body while USD's rate is 25000
- **THEN** the stored `exchangeRate` is 25000

#### Scenario: Changing the currency re-stamps the rate
- **WHEN** a USD transaction stored at rate 25000 is updated to `currencyCode` `VND` (rate 1)
- **THEN** its stored `exchangeRate` becomes 1
