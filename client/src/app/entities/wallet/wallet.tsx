import React, { useEffect, useState } from 'react';
import { Button, Table } from 'react-bootstrap';
import { JhiItemCount, JhiPagination, Translate, getPaginationState } from 'react-jhipster';
import { Link, useLocation, useNavigate } from 'react-router';

import { faSort, faSortDown, faSortUp } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { useAppDispatch, useAppSelector } from 'app/config/store';
import { overridePaginationStateWithQueryParams } from 'app/shared/util/entity-utils';
import { ASC, DESC, ITEMS_PER_PAGE, SORT } from 'app/shared/util/pagination.constants';

import { getEntities } from './wallet.reducer';

export const Wallet = () => {
  const dispatch = useAppDispatch();

  const pageLocation = useLocation();
  const navigate = useNavigate();

  const [paginationState, setPaginationState] = useState(
    overridePaginationStateWithQueryParams(getPaginationState(pageLocation, ITEMS_PER_PAGE, 'id'), pageLocation.search),
  );

  const walletList = useAppSelector(state => state.wallet.entities);
  const loading = useAppSelector(state => state.wallet.loading);
  const totalItems = useAppSelector(state => state.wallet.totalItems);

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
      <h2 id="wallet-heading" data-cy="WalletHeading">
        <Translate contentKey="jhrustApp.wallet.home.title">Wallets</Translate>
        <div className="d-flex justify-content-end">
          <Button className="me-2" variant="info" onClick={handleSyncList} disabled={loading}>
            <FontAwesomeIcon icon="sync" spin={loading} />{' '}
            <Translate contentKey="jhrustApp.wallet.home.refreshListLabel">Refresh List</Translate>
          </Button>
          <Link to="/wallet/new" className="btn btn-primary jh-create-entity" id="jh-create-entity" data-cy="entityCreateButton">
            <FontAwesomeIcon icon="plus" />
            &nbsp;
            <Translate contentKey="jhrustApp.wallet.home.createLabel">Create new Wallet</Translate>
          </Link>
        </div>
      </h2>
      <div className="table-responsive">
        {walletList?.length > 0 ? (
          <Table responsive>
            <thead>
              <tr>
                <th className="hand" onClick={sort('id')}>
                  <Translate contentKey="jhrustApp.wallet.id">ID</Translate> <FontAwesomeIcon icon={getSortIconByFieldName('id')} />
                </th>
                <th className="hand" onClick={sort('name')}>
                  <Translate contentKey="jhrustApp.wallet.name">Name</Translate> <FontAwesomeIcon icon={getSortIconByFieldName('name')} />
                </th>
                <th className="hand" onClick={sort('walletType')}>
                  <Translate contentKey="jhrustApp.wallet.walletType">Wallet Type</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('walletType')} />
                </th>
                <th className="hand" onClick={sort('currencyCode')}>
                  <Translate contentKey="jhrustApp.wallet.currencyCode">Currency Code</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('currencyCode')} />
                </th>
                <th className="hand" onClick={sort('initialBalance')}>
                  <Translate contentKey="jhrustApp.wallet.initialBalance">Initial Balance</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('initialBalance')} />
                </th>
                <th className="hand" onClick={sort('currentBalance')}>
                  <Translate contentKey="jhrustApp.wallet.currentBalance">Current Balance</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('currentBalance')} />
                </th>
                <th className="hand" onClick={sort('creditLimit')}>
                  <Translate contentKey="jhrustApp.wallet.creditLimit">Credit Limit</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('creditLimit')} />
                </th>
                <th className="hand" onClick={sort('statementDay')}>
                  <Translate contentKey="jhrustApp.wallet.statementDay">Statement Day</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('statementDay')} />
                </th>
                <th className="hand" onClick={sort('paymentDueDay')}>
                  <Translate contentKey="jhrustApp.wallet.paymentDueDay">Payment Due Day</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('paymentDueDay')} />
                </th>
                <th className="hand" onClick={sort('icon')}>
                  <Translate contentKey="jhrustApp.wallet.icon">Icon</Translate> <FontAwesomeIcon icon={getSortIconByFieldName('icon')} />
                </th>
                <th className="hand" onClick={sort('color')}>
                  <Translate contentKey="jhrustApp.wallet.color">Color</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('color')} />
                </th>
                <th className="hand" onClick={sort('excludeFromReport')}>
                  <Translate contentKey="jhrustApp.wallet.excludeFromReport">Exclude From Report</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('excludeFromReport')} />
                </th>
                <th className="hand" onClick={sort('archived')}>
                  <Translate contentKey="jhrustApp.wallet.archived">Archived</Translate>{' '}
                  <FontAwesomeIcon icon={getSortIconByFieldName('archived')} />
                </th>
                <th>
                  <Translate contentKey="jhrustApp.wallet.owner">Owner</Translate> <FontAwesomeIcon icon="sort" />
                </th>
                <th />
              </tr>
            </thead>
            <tbody>
              {walletList.map(wallet => (
                <tr key={`entity-${wallet.id}`} data-cy="entityTable">
                  <td>
                    <Button as={Link as any} to={`/wallet/${wallet.id}`} variant="link" size="sm">
                      {wallet.id}
                    </Button>
                  </td>
                  <td>{wallet.name}</td>
                  <td>{wallet.walletType}</td>
                  <td>{wallet.currencyCode}</td>
                  <td>{wallet.initialBalance}</td>
                  <td>{wallet.currentBalance}</td>
                  <td>{wallet.creditLimit}</td>
                  <td>{wallet.statementDay}</td>
                  <td>{wallet.paymentDueDay}</td>
                  <td>{wallet.icon}</td>
                  <td>{wallet.color}</td>
                  <td>{wallet.excludeFromReport ? 'true' : 'false'}</td>
                  <td>{wallet.archived ? 'true' : 'false'}</td>
                  <td>{wallet.owner ? wallet.owner.login : ''}</td>
                  <td className="text-end">
                    <div className="btn-group flex-btn-group-container">
                      <Button as={Link as any} to={`/wallet/${wallet.id}`} variant="info" size="sm" data-cy="entityDetailsButton">
                        <FontAwesomeIcon icon="eye" />{' '}
                        <span className="d-none d-md-inline">
                          <Translate contentKey="entity.action.view">View</Translate>
                        </span>
                      </Button>
                      <Button
                        as={Link as any}
                        to={`/wallet/${wallet.id}/edit?page=${paginationState.activePage}&sort=${paginationState.sort},${paginationState.order}`}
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
                          (globalThis.location.href = `/wallet/${wallet.id}/delete?page=${paginationState.activePage}&sort=${paginationState.sort},${paginationState.order}`)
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
              <Translate contentKey="jhrustApp.wallet.home.notFound">No Wallets found</Translate>
            </div>
          )
        )}
      </div>
      {totalItems ? (
        <div className={walletList && walletList.length > 0 ? '' : 'd-none'}>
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

export default Wallet;
