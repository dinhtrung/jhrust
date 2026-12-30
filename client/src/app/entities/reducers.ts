import budget from 'app/entities/budget/budget.reducer';
import category from 'app/entities/category/category.reducer';
import currency from 'app/entities/currency/currency.reducer';
import event from 'app/entities/event/event.reducer';
import recurringTransaction from 'app/entities/recurring-transaction/recurring-transaction.reducer';
import transaction from 'app/entities/transaction/transaction.reducer';
import wallet from 'app/entities/wallet/wallet.reducer';
/* jhipster-needle-add-reducer-import - JHipster will add reducer here */

const entitiesReducers = {
  currency,
  wallet,
  category,
  event,
  transaction,
  budget,
  recurringTransaction,
  // jhipster-needle-add-reducer-combine - JHipster will add reducer here
};

export default entitiesReducers;
