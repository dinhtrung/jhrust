# Open questions — change set `money-lover-features`

Questions this change set leaves open, for the owner to settle. Until one is answered the
change set keeps the **assumption** recorded under it; the proposal, design and delta specs
already read that way. Extracted from `design.md` and the delta specs; none introduces a claim
that is not grounded there. A recommendation per question is given in the round posted with
the pull request.

1. **Sub-category hierarchy is a Money Lover feature the model does not carry.** Money Lover
   nests categories (e.g. "Ăn uống › Trưa"); `moneylover.jdl:37-44` defines `Category` with
   no parent reference and `category-management` specifies a flat list.

   *Assumed until answered:* categories stay flat; no `parent_id`.

   *Would close it:* Say whether `Category` gets a self-referencing `parent_id` (ManyToOne to
   Category) or stays flat.

2. **Do multiple users share a wallet, or is every ledger isolated?** D10 assumes isolated
   accounts; Money Lover's family plan lets several accounts share one wallet. The model has
   only a single `owner` reference on `Wallet` (`moneylover.jdl:84`).

   *Assumed until answered:* every account owns its own wallets and transactions; no sharing.

   *Would close it:* Say whether a wallet can be shared between accounts (then invite,
   membership and per-member permission have to be modelled).

3. **Deleting a user leaves their records orphaned.** `delete_user`
   (`server/src/handlers/user.rs:410-422`) removes only the user document, while wallets and
   transactions keep `owner_id` pointing at a vanished user. No requirement in
   `multi-user-management` says what happens to those rows.

   *Assumed until answered:* deleting a user cascades to the records they own.

   *Would close it:* Choose cascade delete, keep the records ownerless, or refuse deletion
   while the user still owns records.

4. **Registration is open and activated immediately.** `enableEmail` is false
   (`.yo-rc.json:22`), `/api/register` is merged into the public routes
   (`server/src/main.rs:195-199`) and the created user is already activated
   (`server/src/handlers/account.rs:300`). `multi-user-management` states this as the rule.

   *Assumed until answered:* anyone may self-register, gets `ROLE_USER`, no email verification.

   *Would close it:* Say whether registration should be admin-only or invite-based instead.

5. **Which timezone decides a calendar month in reports?** Transactions store `Instant`
   (`transactionDate` as BSON date, UTC) while `reporting` speaks of a calendar
   month; a transaction at 00:30 UTC+7 falls in the previous month when using UTC.

   *Assumed until answered:* UTC month boundaries (matching the timestamp stored).

   *Would close it:* Say whether month boundaries use `Asia/Ho_Chi_Minh`.

6. **What triggers a due recurring rule to materialise?** `recurring-transactions` says a due
   rule creates a transaction "when evaluated"; the server has no scheduler in the tree.

   *Assumed until answered:* evaluation on read of the rules plus an explicit trigger
   endpoint.

   *Would close it:* Choose on-read, a background task, or an explicit endpoint only.

7. **Editing a currency rate rewrites past reports.** D6 converts at read time using
   `currency.exchangeRate`; a transaction stores `currencyCode` but no rate snapshot.

   *Assumed until answered:* conversion uses the currency's current `exchangeRate`.

   *Would close it:* Say whether the transaction should snapshot the rate at creation.

8. **More than one budget for one category and period?** `budget-management` assumes a single
   active budget per category (per wallet scope, per period) but neither the model nor the
   spec forbids several.

   *Assumed until answered:* one active budget per category, wallet scope and period.

   *Would close it:* Say whether several budgets may overlap for the same category.

9. **`currentBalance` is stored and maintained on every write.** `wallet-management` requires
   `currentBalance` to move with each transaction create/delete; a concurrent write can lose
   an update compared with recomputing from the ledger.

   *Assumed until answered:* the stored field is maintained in the same write path.

   *Would close it:* Say whether the balance should be recomputed from transactions on read
   instead of stored.
