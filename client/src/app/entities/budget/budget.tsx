import React, { useEffect, useState } from 'react';
import { Button, Table } from 'react-bootstrap';
import { JhiItemCount, JhiPagination, TextFormat, Translate, getPaginationState } from 'react-jhipster';
import { Link, useLocation, useNavigate } from 'react-router';

import { faSort, faSortDown, faSortUp } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { APP_LOCAL_DATE_FORMAT } from 'app/config/constants';
import { useAppDispatch, useAppSelector } from 'app/config/store';
import { overridePaginationStateWithQueryParams } from 'app/shared/util/entity-utils';
import { ASC, DESC, ITEMS_PER_PAGE, SORT } from 'app/shared/util/pagination.constants';

import { getEntities } from './budget.reducer';

export const Budget = () => {
  const dispatch = useAppDispatch();

  const pageLocation = useLocation();
  const navigate = useNavigate();

  const [paginationState, setPaginationState] = useState(
    overridePaginationStateWithQueryParams(getPaginationState(pageLocation, ITEMS_PER_PAGE, 'id'), pageLocation.search),
  );

  const budgetList = useAppSelector(state => state.budget.entities);
  const loading = useAppSelector(state => state.budget.loading);
  const totalItems = useAppSelector(state => state.budget.totalItems);

  const getAllEntities = () => {
    dispatch(
      getEntities({
        page: paginationState.activePage - 1,
        size: paginationState.itemsPerPage,
        sort: `${paginationState.sort},${paginationState.order}`,
      }),
    );
  };

  const sortEntities = () => {
    getAllEntities();
    const endURL = `?page=${paginationState.activePage}&sort=${paginationState.sort},${paginationState.order}`;
    if (pageLocation.search !== endURL) {
      navigate(`${pageLocation.pathname}${endURL}`);
    }
  };

  useEffect(() => {
    sortEntities();
  }, [paginationState.activePage, paginationState.order, paginationState.sort]);

  useEffect(() => {
    const params = new URLSearchParams(pageLocation.search);
    const page = params.get('page');
    const sort = params.get(SORT);
    if (page && sort) {
      const sortSplit = sort.split(',');
      setPaginationState({
        ...paginationState,
        activePage: +page,
        sort: sortSplit[0],
        order: sortSplit[1],
      });
    }
  }, [pageLocation.search]);

  const sort = p => () => {
    setPaginationState({
      ...paginationState,
      order: paginationState.order === ASC ? DESC : ASC,
      sort: p,
    });
  };

  const handlePagination = currentPage =>
    setPaginationState({
      ...paginationState,
      activePage: currentPage,
    });

  const handleSyncList = () => {
    sortEntities();
  };

  const getSortIconByFieldName = (fieldName: string) => {
    const sortFieldName = paginationState.sort;
    const { order } = paginationState;
    if (sortFieldName !== fieldName) {
      return faSort;
    }
    return order === ASC ? faSortUp : faSortDown;
  };

  return (
    <div>
      <h2 id="budget-heading" data-cy="BudgetHeading">
        <Translate contentKey="jhrustApp.budget.home.title">Budgets</Translate>
        <div className="d-flex justify-content-end">
          <Button className="me-2" variant="info" onClick={handleSyncList} disabled={loading}>
            <FontAwesomeIcon icon="sync" spin={loading} />{' '}
            <Translate contentKey="jhrustApp.budget.home.refreshListLabel">Refresh List</Translate>
          </Button>
          <Link to="/budget/new" className="btn btn-primary jh-create-entity" id="jh-create-entity" data-cy="entityCreateButton">
            <FontAwesomeIcon icon="plus" />
            &nbsp;
            <Translate contentKey="jhrustApp.budget.home.createLabel">Create new Budget</Translate>
          </Link>
        </div>
      </h2>
      <div className="table-responsive">
        {budgetList?.length > 0 ? (
          <Table responsive>
            <thead>
              <tr>
                <th className="hand" onClick={sort('id')}>
                  <Translate contentKey="jhrustApp.budget.id">ID</Translate> <FontAwesomeIcon icon={getSortIconByFieldName('id')} />
                </th>
                <th className="hand" onClick={sort('name')}>
                  <Translate contentKey="jhrustApp.budget.name">Name</Translate> <FontAwesomeIcon icon={getSortIconByFieldName('name')} />
                </th>
                <th className="hand" onClick={sort('amount')}>
                  <Translate contentKey="jhrustApp.budget.amount">Amount</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('amount')} />
                </th>
                <th className="hand" onClick={sort('budgetPeriod')}>
                  <Translate contentKey="jhrustApp.budget.budgetPeriod">Budget Period</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('budgetPeriod')} />
                </th>
                <th className="hand" onClick={sort('startDate')}>
                  <Translate contentKey="jhrustApp.budget.startDate">Start Date</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('startDate')} />
                </th>
                <th className="hand" onClick={sort('endDate')}>
                  <Translate contentKey="jhrustApp.budget.endDate">End Date</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('endDate')} />
                </th>
                <th className="hand" onClick={sort('alertThresholdPercent')}>
                  <Translate contentKey="jhrustApp.budget.alertThresholdPercent">Alert Threshold Percent</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('alertThresholdPercent')} />
                </th>
                <th className="hand" onClick={sort('notifyEnabled')}>
                  <Translate contentKey="jhrustApp.budget.notifyEnabled">Notify Enabled</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('notifyEnabled')} />
                </th>
                <th>
                  <Translate contentKey="jhrustApp.budget.category">Category</Translate> <FontAwesomeIcon icon="sort" />
                </th>
                <th>
                  <Translate contentKey="jhrustApp.budget.wallet">Wallet</Translate> <FontAwesomeIcon icon="sort" />
                </th>
                <th>
                  <Translate contentKey="jhrustApp.budget.owner">Owner</Translate> <FontAwesomeIcon icon="sort" />
                </th>
                <th />
              </tr>
            </thead>
            <tbody>
              {budgetList.map(budget => (
                <tr key={`entity-${budget.id}`} data-cy="entityTable">
                  <td>
                    <Button as={Link as any} to={`/budget/${budget.id}`} variant="link" size="sm">
                      {budget.id}
                    </Button>
                  </td>
                  <td>{budget.name}</td>
                  <td>{budget.amount}</td>
                  <td>{budget.budgetPeriod}</td>
                  <td>{budget.startDate ? <TextFormat type="date" value={budget.startDate} format={APP_LOCAL_DATE_FORMAT} /> : null}</td>
                  <td>{budget.endDate ? <TextFormat type="date" value={budget.endDate} format={APP_LOCAL_DATE_FORMAT} /> : null}</td>
                  <td>{budget.alertThresholdPercent}</td>
                  <td>{budget.notifyEnabled ? 'true' : 'false'}</td>
                  <td>{budget.category ? <Link to={`/category/${budget.category.id}`}>{budget.category.name}</Link> : ''}</td>
                  <td>{budget.wallet ? <Link to={`/wallet/${budget.wallet.id}`}>{budget.wallet.name}</Link> : ''}</td>
                  <td>{budget.owner ? budget.owner.login : ''}</td>
                  <td className="text-end">
                    <div className="btn-group flex-btn-group-container">
                      <Button as={Link as any} to={`/budget/${budget.id}`} variant="info" size="sm" data-cy="entityDetailsButton">
                        <FontAwesomeIcon icon="eye" />{' '}
                        <span className="d-none d-md-inline">
                          <Translate contentKey="entity.action.view">View</Translate>
                        </span>
                      </Button>
                      <Button
                        as={Link as any}
                        to={`/budget/${budget.id}/edit?page=${paginationState.activePage}&sort=${paginationState.sort},${paginationState.order}`}
                        variant="primary"
                        size="sm"
                        data-cy="entityEditButton"
                      >
                        <FontAwesomeIcon icon="pencil-alt" />{' '}
                        <span className="d-none d-md-inline">
                          <Translate contentKey="entity.action.edit">Edit</Translate>
                        </span>
                      </Button>
                      <Button
                        onClick={() =>
                          (globalThis.location.href = `/budget/${budget.id}/delete?page=${paginationState.activePage}&sort=${paginationState.sort},${paginationState.order}`)
                        }
                        variant="danger"
                        size="sm"
                        data-cy="entityDeleteButton"
                      >
                        <FontAwesomeIcon icon="trash" />{' '}
                        <span className="d-none d-md-inline">
                          <Translate contentKey="entity.action.delete">Delete</Translate>
                        </span>
                      </Button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </Table>
        ) : (
          !loading && (
            <div className="alert alert-warning">
              <Translate contentKey="jhrustApp.budget.home.notFound">No Budgets found</Translate>
            </div>
          )
        )}
      </div>
      {totalItems ? (
        <div className={budgetList && budgetList.length > 0 ? '' : 'd-none'}>
          <div className="justify-content-center d-flex">
            <JhiItemCount page={paginationState.activePage} total={totalItems} itemsPerPage={paginationState.itemsPerPage} i18nEnabled />
          </div>
          <div className="justify-content-center d-flex">
            <JhiPagination
              activePage={paginationState.activePage}
              onSelect={handlePagination}
              maxButtons={5}
              itemsPerPage={paginationState.itemsPerPage}
              totalItems={totalItems}
            />
          </div>
        </div>
      ) : (
        ''
      )}
    </div>
  );
};

export default Budget;
