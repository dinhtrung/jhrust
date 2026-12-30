## Purpose

The currency catalogue and the exchange rates used to express wallets and reports in one currency.

## ADDED Requirements

### Requirement: Currency catalogue

A currency SHALL carry a required 3-letter uppercase `code` (unique), a required `name` (max 100), an optional `symbol` (max 10), a required `decimalPlaces` (0–4), a required `exchangeRate` (≥ 0) and a required boolean `active`.

#### Scenario: VND entry created without decimals
- **WHEN** a currency is created with code `VND`, name "Vietnamese dong", `decimalPlaces` 0, `exchangeRate` 1 and `active` true
- **THEN** the currency is stored and returned with those values

#### Scenario: Duplicate code rejected
- **WHEN** a currency is created with a code that already exists
- **THEN** the request is rejected with a 409 conflict or 400 validation error mentioning the code

#### Scenario: Code longer than three characters rejected
- **WHEN** a currency is created with code `VNDN`
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Negative exchange rate rejected
- **WHEN** a currency is created with an `exchangeRate` below 0
- **THEN** the request is rejected with a 400 validation error

### Requirement: Exchange rate is snapshotted at transaction creation

A transaction SHALL store the `exchangeRate` of its `currencyCode` at creation; report aggregation SHALL convert using that stored rate and never the currency's current rate, so editing a currency never rewrites past reports.

#### Scenario: Transaction takes the current rate at creation
- **WHEN** a 100 USD transaction is created while USD has `exchangeRate` 25000 against VND
- **THEN** the transaction stores `exchangeRate` 25000 and a VND report counts 2500000 for it

#### Scenario: Later rate change leaves past reports untouched
- **WHEN** USD's `exchangeRate` is later changed to 26000
- **THEN** the earlier transaction still converts at 25000 in its month's report

#### Scenario: Same-currency amount unchanged
- **WHEN** a VND transaction (rate 1) is aggregated into a VND report
- **THEN** its amount is used without conversion
