## Purpose

Screens for the planning features: budgets with progress and alerts, events with totals and
linked transactions, and recurring rules with pause/resume and the evaluate trigger.

## ADDED Requirements

### Requirement: Budget list with progress and alert state

The budget screen SHALL list the caller's budgets with category, optional wallet scope, amount, period range, derived spent and remaining, a progress visual and an alerted state, using the `spent`, `alerted`, `periodStart` and `periodEnd` fields returned by the API.

#### Scenario: Spending budget shows progress
- **WHEN** a budget of 2000000 has spent 1600000 and alert threshold 80 percent
- **THEN** its card shows spent, remaining, a progress bar and the alerted state

#### Scenario: Wallet scope is visible
- **WHEN** a budget has no wallet reference
- **THEN** its card labels the scope as all wallets

### Requirement: Budget create and edit form

The form SHALL collect name, category (required), optional wallet scope, amount, `budgetPeriod` (MONTHLY, WEEKLY, YEARLY, CUSTOM), `startDate`, `endDate` required for `CUSTOM` and not before `startDate`, `alertThresholdPercent` 0–100 and `notifyEnabled`. A 409 overlap rejection SHALL display the server's message naming the conflict.

#### Scenario: Custom budget requires a valid end date
- **WHEN** the user picks `CUSTOM` without an end date or with an end date before the start
- **THEN** the form blocks submission with an inline validation message

#### Scenario: Duplicate overlapping budget explained
- **WHEN** the server responds 409 to a second overlapping monthly budget on "Bia"
- **THEN** the conflict message is shown and the existing budgets remain visible

### Requirement: Event list and detail with totals

The event screen SHALL list events and an event detail SHALL show name, date range, note, the API's total and contributing transaction count, and the linked transactions list. Event totals SHALL be shown in the base reporting currency.

#### Scenario: Event detail shows total and linked transactions
- **WHEN** an event links a −100000 allowed expense and a −20000 excluded expense
- **THEN** the detail shows total −100000, count 1 and lists both linked transactions with the excluded marker

#### Scenario: Open-ended event renders cleanly
- **WHEN** an event has no start or end date
- **THEN** the detail renders without an empty date range label or broken layout

### Requirement: Event create, edit and delete

The event form SHALL collect name (required), optional start and end dates with end on or after start, and optional note. Deleting an event SHALL confirm and explain that linked transactions are kept without the event.

#### Scenario: End before start rejected inline
- **WHEN** the user enters an end date earlier than the start date
- **THEN** the form shows the validation message and does not submit

#### Scenario: Delete explains detaching
- **WHEN** the user confirms deleting an event with three linked transactions
- **THEN** the confirmation says the transactions will be kept, and after deletion they remain in the ledger without the event

### Requirement: Recurring rule list and form

The recurring screen SHALL list rules with name, signed amount, frequency, interval count, next run date, active or paused state, category and wallet; the form SHALL validate `intervalCount` of at least 1, a frequency in DAILY, WEEKLY, MONTHLY, YEARLY, and required category and wallet, and support pause and resume without deleting materialised transactions.

#### Scenario: Paused rule is clearly marked
- **WHEN** a rule has `active` false
- **THEN** its row shows a paused state and a resume action

#### Scenario: Interval below one rejected
- **WHEN** the user enters interval count 0
- **THEN** the form shows the validation message and does not submit

#### Scenario: Pause keeps generated transactions
- **WHEN** the user pauses a rule that generated two transactions
- **THEN** both transactions remain in the ledger and the rule shows paused

### Requirement: Explicit recurring evaluation trigger

The recurring screen SHALL provide an evaluate-now action that calls `POST /api/recurring-transactions/evaluate`, reports how many transactions were created, and refreshes the rules' next run dates.

#### Scenario: Evaluate reports created count
- **WHEN** the user triggers evaluation and one rule is due
- **THEN** the screen reports one created transaction and the rule's next run date advances
