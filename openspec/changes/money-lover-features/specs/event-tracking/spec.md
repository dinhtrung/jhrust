## Purpose

Named, time-bounded events (a trip, Tết, a wedding) that group transactions so their total can be read as one number, mirroring the Event column of the Money Lover export.

## ADDED Requirements

### Requirement: Event identity

An event SHALL carry a required `name` (1–120 chars), optional `startDate` and `endDate`, and an optional `note`; when both dates are present `endDate` SHALL be on or after `startDate`.

#### Scenario: Event with date range created
- **WHEN** an event is created with name "Tết 2027", `startDate` 2027-01-17 and `endDate` 2027-02-16
- **THEN** it is stored and returned with that date range

#### Scenario: End date before start date rejected
- **WHEN** an event is created with `endDate` earlier than `startDate`
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Open-ended event allowed
- **WHEN** an event is created with a name and no dates
- **THEN** it is stored with both dates null

### Requirement: Event totals

The total of an event SHALL be the signed sum, converted to the base reporting currency using each transaction's stored `exchangeRate`, of its linked transactions that are not `excludeReport` true, not `TRANSFER` legs and not on wallets with `excludeFromReport` true; the event detail SHALL expose that total and the number of contributing transactions.

#### Scenario: Event total excludes flagged rows
- **WHEN** an event links a −100000 expense and a −20000 expense flagged `excludeReport` true
- **THEN** the event total is −100000 and its transaction count is 1

#### Scenario: Transfer legs ignored in event totals
- **WHEN** an event links a `TRANSFER` leg of −500000
- **THEN** the event total is unchanged by that leg

### Requirement: Deleting an event detaches its transactions

Deleting an event SHALL clear the event reference on its transactions and SHALL NOT delete those transactions.

#### Scenario: Delete event keeps transactions
- **WHEN** an event with three linked transactions is deleted
- **THEN** the three transactions still exist with no event reference
