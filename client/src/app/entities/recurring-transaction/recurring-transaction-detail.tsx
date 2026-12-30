import React, { useEffect } from 'react';
import { Button, Col, Row } from 'react-bootstrap';
import { TextFormat, Translate } from 'react-jhipster';
import { Link, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { APP_LOCAL_DATE_FORMAT } from 'app/config/constants';
import { useAppDispatch, useAppSelector } from 'app/config/store';

import { getEntity } from './recurring-transaction.reducer';

export const RecurringTransactionDetail = () => {
  const dispatch = useAppDispatch();

  const { id } = useParams<'id'>();

  useEffect(() => {
    dispatch(getEntity(id!));
  }, []);

  const recurringTransactionEntity = useAppSelector(state => state.recurringTransaction.entity);
  return (
    <Row>
      <Col md="8">
        <h2 data-cy="recurringTransactionDetailsHeading">
          <Translate contentKey="jhrustApp.recurringTransaction.detail.title">RecurringTransaction</Translate>
        </h2>
        <dl className="jh-entity-details">
          <dt>
            <span id="id">
              <Translate contentKey="global.field.id">ID</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.id}</dd>
          <dt>
            <span id="name">
              <Translate contentKey="jhrustApp.recurringTransaction.name">Name</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.name}</dd>
          <dt>
            <span id="amount">
              <Translate contentKey="jhrustApp.recurringTransaction.amount">Amount</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.amount}</dd>
          <dt>
            <span id="frequency">
              <Translate contentKey="jhrustApp.recurringTransaction.frequency">Frequency</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.frequency}</dd>
          <dt>
            <span id="intervalCount">
              <Translate contentKey="jhrustApp.recurringTransaction.intervalCount">Interval Count</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.intervalCount}</dd>
          <dt>
            <span id="nextRunDate">
              <Translate contentKey="jhrustApp.recurringTransaction.nextRunDate">Next Run Date</Translate>
            </span>
          </dt>
          <dd>
            {recurringTransactionEntity.nextRunDate ? (
              <TextFormat value={recurringTransactionEntity.nextRunDate} type="date" format={APP_LOCAL_DATE_FORMAT} />
            ) : null}
          </dd>
          <dt>
            <span id="active">
              <Translate contentKey="jhrustApp.recurringTransaction.active">Active</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.active ? 'true' : 'false'}</dd>
          <dt>
            <span id="note">
              <Translate contentKey="jhrustApp.recurringTransaction.note">Note</Translate>
            </span>
          </dt>
          <dd>{recurringTransactionEntity.note}</dd>
          <dt>
            <Translate contentKey="jhrustApp.recurringTransaction.category">Category</Translate>
          </dt>
          <dd>{recurringTransactionEntity.category ? recurringTransactionEntity.category.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.recurringTransaction.wallet">Wallet</Translate>
          </dt>
          <dd>{recurringTransactionEntity.wallet ? recurringTransactionEntity.wallet.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.recurringTransaction.owner">Owner</Translate>
          </dt>
          <dd>{recurringTransactionEntity.owner ? recurringTransactionEntity.owner.login : ''}</dd>
        </dl>
        <Button as={Link as any} to="/recurring-transaction" replace variant="info" data-cy="entityDetailsBackButton">
          <FontAwesomeIcon icon="arrow-left" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.back">Back</Translate>
          </span>
        </Button>
        &nbsp;
        <Button as={Link as any} to={`/recurring-transaction/${recurringTransactionEntity.id}/edit`} replace variant="primary">
          <FontAwesomeIcon icon="pencil-alt" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.edit">Edit</Translate>
          </span>
        </Button>
      </Col>
    </Row>
  );
};

export default RecurringTransactionDetail;
