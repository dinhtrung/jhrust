import React from 'react';
import { Route } from 'react-router';

import ErrorBoundaryRoutes from 'app/shared/error/error-boundary-routes';

import RecurringTransaction from './recurring-transaction';
import RecurringTransactionDeleteDialog from './recurring-transaction-delete-dialog';
import RecurringTransactionDetail from './recurring-transaction-detail';
import RecurringTransactionUpdate from './recurring-transaction-update';

const RecurringTransactionRoutes = () => (
  <ErrorBoundaryRoutes>
    <Route index element={<RecurringTransaction />} />
    <Route path="new" element={<RecurringTransactionUpdate />} />
    <Route path=":id">
      <Route index element={<RecurringTransactionDetail />} />
      <Route path="edit" element={<RecurringTransactionUpdate />} />
      <Route path="delete" element={<RecurringTransactionDeleteDialog />} />
    </Route>
  </ErrorBoundaryRoutes>
);

export default RecurringTransactionRoutes;
