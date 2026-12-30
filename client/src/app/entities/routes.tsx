import React from 'react';
import { Route } from 'react-router'; // eslint-disable-line

import ErrorBoundaryRoutes from 'app/shared/error/error-boundary-routes';
import PageNotFound from 'app/shared/error/page-not-found';

import Budget from './budget';
import Category from './category';
import Currency from './currency';
import Event from './event';
import RecurringTransaction from './recurring-transaction';
import Transaction from './transaction';
import Wallet from './wallet';
/* jhipster-needle-add-route-import - JHipster will add routes here */

export default () => {
  return (
    <div>
      <ErrorBoundaryRoutes>
        {/* prettier-ignore */}
        <Route path="/currency/*" element={<Currency />} />
        <Route path="/wallet/*" element={<Wallet />} />
        <Route path="/category/*" element={<Category />} />
        <Route path="/event/*" element={<Event />} />
        <Route path="/transaction/*" element={<Transaction />} />
        <Route path="/budget/*" element={<Budget />} />
        <Route path="/recurring-transaction/*" element={<RecurringTransaction />} />
        {/* jhipster-needle-add-route-path - JHipster will add routes here */}
        <Route path="*" element={<PageNotFound />} />
      </ErrorBoundaryRoutes>
    </div>
  );
};
