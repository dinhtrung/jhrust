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

### Requirement: Exchange-rate conversion in reports

When an amount is aggregated into a report currency different from its own `currencyCode`, the aggregate SHALL convert it using the currency's `exchangeRate`; amounts already in the report currency SHALL be used as-is.

#### Scenario: Foreign-currency amount converted
- **WHEN** a 100 USD transaction (exchangeRate 25000 against VND) is aggregated into a VND report
- **THEN** the report counts 2500000 VND for that transaction

#### Scenario: Same-currency amount unchanged
- **WHEN** a VND transaction is aggregated into a VND report
- **THEN** its amount is used without conversion
