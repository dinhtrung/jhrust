## Purpose

Recurring rules that describe a periodic bill or income and materialise a transaction each time the rule comes due.

## ADDED Requirements

### Requirement: Recurring rule fields

A recurring rule SHALL carry a required `name` (1–120 chars), a required signed `amount`, a required `frequency` in `DAILY`, `WEEKLY`, `MONTHLY`, `YEARLY`, a required `intervalCount` (≥ 1), a required `nextRunDate`, a required boolean `active`, a required category reference, a required wallet reference and an optional `note`.

#### Scenario: Monthly recurring rule created
- **WHEN** a rule is created with name "Thuê nhà", amount −6709000, `frequency` `MONTHLY`, `intervalCount` 1, `nextRunDate` 2027-01-10, `active` true, a category and a wallet
- **THEN** it is stored and returned with those values

#### Scenario: Interval below one rejected
- **WHEN** a rule is created with `intervalCount` 0
- **THEN** the request is rejected with a 400 validation error

#### Scenario: Category and wallet are mandatory
- **WHEN** a rule is submitted without a category or without a wallet reference
- **THEN** the request is rejected with a 400 validation error

### Requirement: Due rule materialises a transaction

Evaluation SHALL use today's date in `Asia/Ho_Chi_Minh`. While an active rule's `nextRunDate` is on or before today, evaluation SHALL create one transaction dated `nextRunDate` (negative amount → `EXPENSE`, positive → `INCOME`, `excludeReport` false) and advance `nextRunDate` by `intervalCount` times the frequency, repeating until it is after today. A paused rule produces nothing.

#### Scenario: Due monthly rule creates one transaction and advances
- **WHEN** an active monthly rule with interval 1 and `nextRunDate` 2027-01-10 is evaluated on 2027-01-12
- **THEN** one transaction dated 2027-01-10 is created and `nextRunDate` becomes 2027-02-10

#### Scenario: Late evaluation catches up each missed due date
- **WHEN** an active monthly rule with interval 1 and `nextRunDate` 2027-01-10 is evaluated on 2027-03-15
- **THEN** transactions dated 2027-01-10, 2027-02-10 and 2027-03-10 are created and `nextRunDate` becomes 2027-04-10

#### Scenario: Rule not yet due does nothing
- **WHEN** an active rule has `nextRunDate` 2027-02-10 and is evaluated on 2027-01-12
- **THEN** no transaction is created and `nextRunDate` is unchanged

#### Scenario: Paused rule does not generate
- **WHEN** a rule has `nextRunDate` in the past but `active` false
- **THEN** evaluating it creates no transaction

### Requirement: Pause and resume

Setting `active` false SHALL pause generation without deleting already materialised transactions; setting it true again SHALL resume from the stored `nextRunDate`.

#### Scenario: Paused rule keeps past transactions
- **WHEN** a rule that has generated two transactions is paused
- **THEN** both transactions remain and no further transaction is created until it is reactivated

### Requirement: Evaluation triggers

Due rules SHALL be evaluated when the rules are listed and through the explicit trigger `POST /api/recurring-transactions/evaluate`; both paths SHALL share one idempotent evaluation so a rule due on one date creates at most one transaction for that due date.

#### Scenario: Two evaluations on the same day create one transaction
- **WHEN** a due monthly rule with interval 1 and `nextRunDate` 2027-01-10 is evaluated twice on 2027-01-12
- **THEN** exactly one transaction exists for 2027-01-10 and `nextRunDate` is 2027-02-10
