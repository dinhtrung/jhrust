# Tasks — money-lover-features

Unbuilt plan; tick each task with the evidence named.

## 1. Enum value-set and range validation (blueprint gap)

- [ ] 1.1 Add validator checks for `walletType` in `{CASH,BANK,CREDIT_CARD,SAVINGS,E_WALLET}` on `CreateWalletDto`/`UpdateWalletDto` — Evidence: `cargo test wallet_type_rejects_unknown` fails with 400 for `DOGECOIN`.
- [ ] 1.2 Add `categoryType` in `{EXPENSE,INCOME,TRANSFER}`, `transactionType` in `{EXPENSE,INCOME,TRANSFER}`, `budgetPeriod` in `{MONTHLY,WEEKLY,YEARLY,CUSTOM}`, `frequency` in `{DAILY,WEEKLY,MONTHLY,YEARLY}` — Evidence: one test per DTO in `server/src/dto/*_dto.rs` rejecting an unknown value.

## 2. Wallet lifecycle (`wallet-management`)

- [ ] 2.1 Compute `currentBalance` on read from `initialBalance` plus the net signed sum of the wallet's transactions (derived, not a stored counter; index `transactions.wallet_id`; `initialBalance` accepts negative values) — Evidence: tests `wallet_balance_derived_from_transactions` (initial 1000, expense −100 → 900, delete → 1000), `concurrent_writes_both_reflected` (−50 and −25 → 925) and `negative_initial_balance_allowed`.
- [ ] 2.2 Hide archived wallets from the default listing unless `includeArchived=true`, while keeping history readable — Evidence: tests `archived_wallet_hidden_from_default_list`, `include_archived_returns_wallet`.
- [ ] 2.3 Exclude wallet `excludeFromReport=true` transactions from report aggregates, category breakdowns, budgets and event totals, keeping balances moving — Evidence: test `excluded_wallet_omitted_from_report_totals`.

## 3. Transaction sign, transfers and ledger (`transaction-tracking`)

- [ ] 3.1 Reject `EXPENSE` with `amount > 0` and `INCOME` with `amount < 0`; reject `amount == 0` — Evidence: `cargo test transaction_sign_matches_type`.
- [ ] 3.2 Implement `POST /api/transactions/transfer` creating two legs sharing `transferGroupId` and exclude legs from totals — Evidence: `cargo test transfer_produces_two_paired_legs`.
- [ ] 3.3 Keep `excludeReport` rows in ledger and balances but out of aggregates — Evidence: `cargo test excluded_transaction_keeps_ledger_row`.

## 4. Category rules (`category-management`)

- [ ] 4.1 Reject a transaction whose category `categoryType` does not match `transactionType`; transfers carry no category — Evidence: `cargo test category_type_mismatch_rejected`.
- [ ] 4.2 Default category listing orders by `sortOrder` then `name` — Evidence: `cargo test category_default_order`.
- [ ] 4.3 Hide archived categories from selection listing unless `includeArchived=true`, while transactions keep their category — Evidence: `cargo test archived_category_hidden_but_referenced` and `cargo test include_archived_returns_category`.

## 5. Budgets (`budget-management`)

- [ ] 5.1 Validate `CUSTOM` requires `endDate >= startDate`; derive other periods from `startDate` (one week `WEEKLY`, one month `MONTHLY`, one year `YEARLY`) — Evidence: `cargo test custom_budget_requires_end_date` and `cargo test weekly_budget_spans_one_week`.
- [ ] 5.2 Implement budget progress (expense sum in category/wallet for the active period, skipping excluded rows, transfer legs and excluded wallets, converted with the stored `exchangeRate`) and the `alertThresholdPercent` alert flag — Evidence: `cargo test budget_alert_fires_at_threshold` and `cargo test budget_progress_converts_currency`.
- [ ] 5.3 Reject a budget whose active range overlaps an existing one for the same (category, wallet scope, `budgetPeriod`) with 409; allow a different wallet scope or a non-overlapping successor period — Evidence: `cargo test duplicate_budget_rejected_409`, `cargo test budget_other_wallet_scope_allowed` and `cargo test budget_next_period_allowed`.

## 6. Events (`event-tracking`)

- [ ] 6.1 Validate `endDate >= startDate` on Event — Evidence: `cargo test event_end_before_start_rejected`.
- [ ] 6.2 Event detail returns total (converted with the stored `exchangeRate`) and count over non-excluded, non-transfer transactions on non-excluded wallets — Evidence: `cargo test event_total_ignores_excluded_rows` and `cargo test event_total_converts_currency`.
- [ ] 6.3 Deleting an event clears `event_id` on its transactions without deleting them — Evidence: `cargo test delete_event_keeps_transactions`.

## 7. Recurring rules (`recurring-transactions`)

- [ ] 7.1 Validate `intervalCount >= 1`, required category and wallet — Evidence: `cargo test recurring_interval_minimum`.
- [ ] 7.2 Materialise a due active rule into one transaction dated `nextRunDate` and advance `nextRunDate` by `intervalCount × frequency`, looping in `Asia/Ho_Chi_Minh` while `nextRunDate` is on or before today (catch up each missed due date; idempotent on same-day re-run) — Evidence: `cargo test due_rule_creates_one_transaction_and_advances` and `cargo test late_evaluation_catches_up_each_due_date`.
- [ ] 7.3 Paused rule (`active=false`) generates nothing and keeps past transactions — Evidence: `cargo test paused_rule_does_not_generate`.
- [ ] 7.4 Wire the two evaluation triggers (rule list read + `POST /api/recurring-transactions/evaluate`) through one idempotent evaluation — Evidence: `cargo test two_evaluations_same_day_create_one_transaction`.

## 8. Currencies (`currency-management`)

- [ ] 8.1 Enforce unique 3-letter uppercase code (duplicate → 409), `exchangeRate >= 0`, `decimalPlaces` 0–4, and require `ROLE_ADMIN` for currency writes — Evidence: `cargo test duplicate_currency_code_rejected` and `cargo test currency_write_requires_admin_role`.
- [ ] 8.2 Add optional `exchangeRate` and `externalId` (max 64, unique per owner index) fields to `Transaction` (JDL + regenerate/migration); stamp `exchangeRate` server-side at creation from the currency's `exchangeRate` (absent `currencyCode` inherits the wallet's currency, unknown code → 400, client value ignored, re-stamp when `currencyCode` changes) — Evidence: `cargo test transaction_snapshots_exchange_rate`, `cargo test transaction_inherits_wallet_currency`, `cargo test unknown_currency_code_rejected` and `cargo test currency_change_restamps_rate`.
- [ ] 8.3 Convert report aggregates using the transaction's stored `exchangeRate` into `REPORTING_CURRENCY` (default `VND`, base rate 1); a later currency-rate edit leaves past reports unchanged — Evidence: `cargo test rate_change_leaves_past_reports_unchanged` and `cargo test report_converts_at_stored_rate`.

## 9. Reporting (`reporting`)

- [ ] 9.1 Add `GET /api/reports/monthly` with month income/expense/net over included non-transfer transactions converted at the stored rate — Evidence: `cargo test monthly_summary_omits_excluded_and_transfers` and `cargo test cross_currency_totals_convert_at_stored_rate`.
- [ ] 9.2 Add category breakdown with total, count and average, ordered by total descending, converted at the stored rate — Evidence: `cargo test category_breakdown_total_count_average`.
- [ ] 9.3 Add the excluded section with inflow and outflow totals converted at the stored rate — Evidence: `cargo test excluded_section_totals`.
- [ ] 9.4 Validate the `YYYY-MM` period; default to current month in `Asia/Ho_Chi_Minh` — Evidence: `cargo test malformed_period_rejected`.
- [ ] 9.5 Group transactions into months using `Asia/Ho_Chi_Minh` (UTC+7) — Evidence: `cargo test late_utc_instant_lands_in_next_local_month` (2026-12-31T17:30:00Z → January 2027).

## 10. CSV exchange (`transaction-import-export`)

- [ ] 10.1 Add `GET /api/transactions/export`: header `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`, `ID` = `externalId` or hex `_id`, date `DD/MM/YYYY`, signed integer amount, quoted fields, transfer legs with empty `Category` — Evidence: `cargo test export_header_matches_money_lover` and `cargo test export_prefers_external_id`.
- [ ] 10.2 Add `POST /api/transactions/import`; validate the header before writing any row — Evidence: `cargo test import_wrong_header_rejected`.
- [ ] 10.3 Import resolves `Category`/`Account`/`Event` by name among the caller's own records, never creates records, reports unresolved rows with row number, infers `transactionType` from the amount sign and parses `Exclude Report` from `True`/`False` — Evidence: `cargo test import_unknown_account_reports_row`, `cargo test import_resolves_only_callers_records` and `cargo test import_infers_type_from_sign`.
- [ ] 10.4 Import stores the CSV `ID` as `externalId` and skips rows whose `ID` the caller already owns — Evidence: `cargo test reimport_same_file_adds_nothing` and `cargo test import_stores_external_id`.

## 11. Access control (`user-access-control`)

- [ ] 11.1 Stamp owner from the authenticated caller on create, ignoring `owner` in the body — Evidence: `cargo test owner_taken_from_token`.
- [ ] 11.2 Filter list/read/update/delete by owner; cross-user read returns 404 — Evidence: `cargo test cross_user_read_returns_404` for each of the seven entity handlers.
- [ ] 11.3 Set audit fields in the service layer and ignore client-supplied values — Evidence: `cargo test create_stamps_audit_fields`.
- [ ] 11.4 Verify `ROLE_ADMIN` is required for `/api/admin/users` and for currency writes (`POST`/`PUT`/`DELETE /api/currencies`) — Evidence: `cargo test admin_route_requires_admin_role` and `cargo test currency_write_requires_admin_role`.

## 12. Multi-user accounts (`multi-user-management`)

- [ ] 12.1 Verify self-registration: `/api/register` lower-cases login/email, rejects duplicates with 400, rejects passwords outside 4–100, creates an activated `ROLE_USER` account — Evidence: `cargo test register_creates_activated_user_with_role_user` and `cargo test register_duplicate_login_rejected`.
- [ ] 12.2 Verify `rememberMe` extends the token lifetime and the token is returned in the response header and as `idToken` — Evidence: `cargo test remember_me_extends_token_lifetime`.
- [ ] 12.3 Verify `/api/account` GET/POST: login immutable, email uniqueness enforced across accounts — Evidence: `cargo test account_update_rejects_email_of_another_user`.
- [ ] 12.4 Verify change-password: wrong current password 400, new password authenticates, old password stops working — Evidence: `cargo test change_password_swaps_credential`.
- [ ] 12.5 Verify `/api/admin/users` CRUD requires `ROLE_ADMIN` and a deleted user can no longer authenticate (tokens issued before deletion remain valid until expiry, D26) — Evidence: `cargo test admin_delete_user_removes_login`.
- [ ] 12.6 Verify `/api/authorities` catalogue starts with `ROLE_USER` and `ROLE_ADMIN` and authority assignment changes a user's access — Evidence: `cargo test authority_assignment_grants_access`.
- [ ] 12.7 Verify `/api/users` never returns a password hash and is paginated with `X-Total-Count` — Evidence: `cargo test user_directory_has_no_credential_field`.
- [ ] 12.8 Cascade user deletion to owned Wallet/Category/Event/Transaction/Budget/RecurringTransaction rows, leaving other users' rows untouched — Evidence: `cargo test delete_user_cascades_owned_records` and `cargo test delete_user_keeps_other_users_records`.
