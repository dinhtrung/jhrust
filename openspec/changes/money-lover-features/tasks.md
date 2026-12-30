# Tasks — money-lover-features

Unbuilt plan; tick each task with the evidence named.

## 1. Enum value-set and range validation (blueprint gap)

- [ ] 1.1 Add validator checks for `walletType` in `{CASH,BANK,CREDIT_CARD,SAVINGS,E_WALLET}` on `CreateWalletDto`/`UpdateWalletDto` — Evidence: `cargo test wallet_type_rejects_unknown` fails with 400 for `DOGECOIN`.
- [ ] 1.2 Add `categoryType` in `{EXPENSE,INCOME,TRANSFER}`, `transactionType` in `{EXPENSE,INCOME,TRANSFER}`, `budgetPeriod` in `{MONTHLY,WEEKLY,YEARLY,CUSTOM}`, `frequency` in `{DAILY,WEEKLY,MONTHLY,YEARLY}` — Evidence: one test per DTO in `server/src/dto/*_dto.rs` rejecting an unknown value.

## 2. Wallet lifecycle (`wallet-management`)

- [ ] 2.1 Compute `currentBalance` on read from `initialBalance` plus the net signed sum of the wallet's transactions (derived, not a stored counter; index `transactions.wallet_id`) — Evidence: tests `wallet_balance_derived_from_transactions` (initial 1000, expense −100 → 900, delete → 1000) and `concurrent_writes_both_reflected` (−50 and −25 → 925).
- [ ] 2.2 Hide archived wallets from the default listing (`archived=false` filter) while keeping history readable — Evidence: test `archived_wallet_hidden_from_default_list`.
- [ ] 2.3 Exclude wallet `excludeFromReport=true` transactions from report aggregates, keeping balances moving — Evidence: test `excluded_wallet_omitted_from_report_totals`.

## 3. Transaction sign, transfers and ledger (`transaction-tracking`)

- [ ] 3.1 Reject `EXPENSE` with `amount > 0` and `INCOME` with `amount < 0`; reject `amount == 0` — Evidence: `cargo test transaction_sign_matches_type`.
- [ ] 3.2 Implement transfer creation as two legs sharing `transferGroupId` and exclude legs from totals — Evidence: `cargo test transfer_produces_two_paired_legs`.
- [ ] 3.3 Keep `excludeReport` rows in ledger and balances but out of aggregates — Evidence: `cargo test excluded_transaction_keeps_ledger_row`.

## 4. Category rules (`category-management`)

- [ ] 4.1 Reject a transaction whose category `categoryType` does not match `transactionType`; transfers carry no category — Evidence: `cargo test category_type_mismatch_rejected`.
- [ ] 4.2 Default category listing orders by `sortOrder` then `name` — Evidence: `cargo test category_default_order`.
- [ ] 4.3 Hide archived categories from selection listing while transactions keep their category — Evidence: `cargo test archived_category_hidden_but_referenced`.

## 5. Budgets (`budget-management`)

- [ ] 5.1 Validate `CUSTOM` requires `endDate >= startDate`; derive other periods from `startDate` — Evidence: `cargo test custom_budget_requires_end_date`.
- [ ] 5.2 Implement budget progress (expense sum in category/wallet for the active period, skipping excluded rows and transfer legs) and the `alertThresholdPercent` alert flag — Evidence: `cargo test budget_alert_fires_at_threshold`.
- [ ] 5.3 Reject a second overlapping active budget for the same (category, wallet scope, period) with 409; allow a different wallet scope — Evidence: `cargo test duplicate_budget_rejected_409` and `cargo test budget_other_wallet_scope_allowed`.

## 6. Events (`event-tracking`)

- [ ] 6.1 Validate `endDate >= startDate` on Event — Evidence: `cargo test event_end_before_start_rejected`.
- [ ] 6.2 Event detail returns total and count over non-excluded, non-transfer transactions — Evidence: `cargo test event_total_ignores_excluded_rows`.
- [ ] 6.3 Deleting an event clears `event_id` on its transactions without deleting them — Evidence: `cargo test delete_event_keeps_transactions`.

## 7. Recurring rules (`recurring-transactions`)

- [ ] 7.1 Validate `intervalCount >= 1`, required category and wallet — Evidence: `cargo test recurring_interval_minimum`.
- [ ] 7.2 Materialise a due active rule into one transaction dated `nextRunDate` and advance `nextRunDate` by `intervalCount × frequency` once (idempotent on same-day re-run) — Evidence: `cargo test due_rule_creates_one_transaction_and_advances`.
- [ ] 7.3 Paused rule (`active=false`) generates nothing and keeps past transactions — Evidence: `cargo test paused_rule_does_not_generate`.
- [ ] 7.4 Wire the two evaluation triggers (rule list read + explicit trigger operation) through one idempotent evaluation — Evidence: `cargo test two_evaluations_same_day_create_one_transaction`.

## 8. Currencies (`currency-management`)

- [ ] 8.1 Enforce unique 3-letter uppercase code and `exchangeRate >= 0`, `decimalPlaces` 0–4 — Evidence: `cargo test duplicate_currency_code_rejected`.
- [ ] 8.2 Add an optional `exchangeRate` field to `Transaction` (JDL + regenerate/migration) and stamp it server-side at creation from the currency's `exchangeRate`, ignoring any client value — Evidence: `cargo test transaction_snapshots_exchange_rate`.
- [ ] 8.3 Convert report aggregates using the transaction's stored `exchangeRate`; a later currency-rate edit leaves past reports unchanged — Evidence: `cargo test rate_change_leaves_past_reports_unchanged`.

## 9. Reporting (`reporting`)

- [ ] 9.1 Add month income/expense/net endpoint over included non-transfer transactions — Evidence: `cargo test monthly_summary_omits_excluded_and_transfers`.
- [ ] 9.2 Add category breakdown with total, count and average, ordered by total descending — Evidence: `cargo test category_breakdown_total_count_average`.
- [ ] 9.3 Add the excluded section with inflow and outflow totals — Evidence: `cargo test excluded_section_totals`.
- [ ] 9.4 Validate the `YYYY-MM` period; default to current month — Evidence: `cargo test malformed_period_rejected`.
- [ ] 9.5 Group transactions into months using `Asia/Ho_Chi_Minh` (UTC+7) — Evidence: `cargo test late_utc_instant_lands_in_next_local_month` (2026-12-31T17:30:00Z → January 2027).

## 10. CSV exchange (`transaction-import-export`)

- [ ] 10.1 Export with header `ID,Note,Amount,Category,Account,Currency,Date,Event,Exclude Report`, date `DD/MM/YYYY`, signed integer amount, quoted fields — Evidence: `cargo test export_header_matches_money_lover`.
- [ ] 10.2 Import validates the header before writing any row — Evidence: `cargo test import_wrong_header_rejected`.
- [ ] 10.3 Import resolves `Category`/`Account`/`Event` by name, never creates records, reports unresolved rows with row number — Evidence: `cargo test import_unknown_account_reports_row`.
- [ ] 10.4 Import skips rows whose `ID` already exists — Evidence: `cargo test reimport_same_file_adds_nothing`.

## 11. Access control (`user-access-control`)

- [ ] 11.1 Stamp owner from the authenticated caller on create, ignoring `owner` in the body — Evidence: `cargo test owner_taken_from_token`.
- [ ] 11.2 Filter list/read/update/delete by owner; cross-user read returns 404 — Evidence: `cargo test cross_user_read_returns_404` for each of the seven entity handlers.
- [ ] 11.3 Set audit fields in the service layer and ignore client-supplied values — Evidence: `cargo test create_stamps_audit_fields`.
- [ ] 11.4 Verify `ROLE_ADMIN` is required for `/api/admin/users` — Evidence: `cargo test admin_route_requires_admin_role`.

## 12. Multi-user accounts (`multi-user-management`)

- [ ] 12.1 Verify self-registration: `/api/register` lower-cases login/email, rejects duplicates with 400, rejects passwords outside 4–100, creates an activated `ROLE_USER` account — Evidence: `cargo test register_creates_activated_user_with_role_user` and `cargo test register_duplicate_login_rejected`.
- [ ] 12.2 Verify `rememberMe` extends the token lifetime and the token is returned in the response header and as `idToken` — Evidence: `cargo test remember_me_extends_token_lifetime`.
- [ ] 12.3 Verify `/api/account` GET/POST: login immutable, email uniqueness enforced across accounts — Evidence: `cargo test account_update_rejects_email_of_another_user`.
- [ ] 12.4 Verify change-password: wrong current password 400, new password authenticates, old password stops working — Evidence: `cargo test change_password_swaps_credential`.
- [ ] 12.5 Verify `/api/admin/users` CRUD requires `ROLE_ADMIN` and a deleted user can no longer authenticate — Evidence: `cargo test admin_delete_user_removes_login`.
- [ ] 12.6 Verify `/api/authorities` catalogue starts with `ROLE_USER` and `ROLE_ADMIN` and authority assignment changes a user's access — Evidence: `cargo test authority_assignment_grants_access`.
- [ ] 12.7 Verify `/api/users` never returns a password hash and is paginated with `X-Total-Count` — Evidence: `cargo test user_directory_has_no_credential_field`.
- [ ] 12.8 Cascade user deletion to owned Wallet/Category/Event/Transaction/Budget/RecurringTransaction rows, leaving other users' rows untouched — Evidence: `cargo test delete_user_cascades_owned_records` and `cargo test delete_user_keeps_other_users_records`.
