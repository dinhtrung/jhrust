import React, { useEffect } from 'react';
import { Button, Col, Row } from 'react-bootstrap';
import { TextFormat, Translate } from 'react-jhipster';
import { Link, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { APP_DATE_FORMAT } from 'app/config/constants';
import { useAppDispatch, useAppSelector } from 'app/config/store';

import { getEntity } from './transaction.reducer';

export const TransactionDetail = () => {
  const dispatch = useAppDispatch();

  const { id } = useParams<'id'>();

  useEffect(() => {
    dispatch(getEntity(id!));
  }, []);

  const transactionEntity = useAppSelector(state => state.transaction.entity);
  return (
    <Row>
      <Col md="8">
        <h2 data-cy="transactionDetailsHeading">
          <Translate contentKey="jhrustApp.transaction.detail.title">Transaction</Translate>
        </h2>
        <dl className="jh-entity-details">
          <dt>
            <span id="id">
              <Translate contentKey="global.field.id">ID</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.id}</dd>
          <dt>
            <span id="note">
              <Translate contentKey="jhrustApp.transaction.note">Note</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.note}</dd>
          <dt>
            <span id="amount">
              <Translate contentKey="jhrustApp.transaction.amount">Amount</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.amount}</dd>
          <dt>
            <span id="transactionDate">
              <Translate contentKey="jhrustApp.transaction.transactionDate">Transaction Date</Translate>
            </span>
          </dt>
          <dd>
            {transactionEntity.transactionDate ? (
              <TextFormat value={transactionEntity.transactionDate} type="date" format={APP_DATE_FORMAT} />
            ) : null}
          </dd>
          <dt>
            <span id="currencyCode">
              <Translate contentKey="jhrustApp.transaction.currencyCode">Currency Code</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.currencyCode}</dd>
          <dt>
            <span id="excludeReport">
              <Translate contentKey="jhrustApp.transaction.excludeReport">Exclude Report</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.excludeReport ? 'true' : 'false'}</dd>
          <dt>
            <span id="transactionType">
              <Translate contentKey="jhrustApp.transaction.transactionType">Transaction Type</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.transactionType}</dd>
          <dt>
            <span id="transferGroupId">
              <Translate contentKey="jhrustApp.transaction.transferGroupId">Transfer Group Id</Translate>
            </span>
          </dt>
          <dd>{transactionEntity.transferGroupId}</dd>
          <dt>
            <Translate contentKey="jhrustApp.transaction.category">Category</Translate>
          </dt>
          <dd>{transactionEntity.category ? transactionEntity.category.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.transaction.wallet">Wallet</Translate>
          </dt>
          <dd>{transactionEntity.wallet ? transactionEntity.wallet.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.transaction.event">Event</Translate>
          </dt>
          <dd>{transactionEntity.event ? transactionEntity.event.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.transaction.owner">Owner</Translate>
          </dt>
          <dd>{transactionEntity.owner ? transactionEntity.owner.login : ''}</dd>
        </dl>
        <Button as={Link as any} to="/transaction" replace variant="info" data-cy="entityDetailsBackButton">
          <FontAwesomeIcon icon="arrow-left" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.back">Back</Translate>
          </span>
        </Button>
        &nbsp;
        <Button as={Link as any} to={`/transaction/${transactionEntity.id}/edit`} replace variant="primary">
          <FontAwesomeIcon icon="pencil-alt" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.edit">Edit</Translate>
          </span>
        </Button>
      </Col>
    </Row>
  );
};

export default TransactionDetail;
