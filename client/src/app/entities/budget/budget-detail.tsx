import React, { useEffect } from 'react';
import { Button, Col, Row } from 'react-bootstrap';
import { TextFormat, Translate } from 'react-jhipster';
import { Link, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { APP_LOCAL_DATE_FORMAT } from 'app/config/constants';
import { useAppDispatch, useAppSelector } from 'app/config/store';

import { getEntity } from './budget.reducer';

export const BudgetDetail = () => {
  const dispatch = useAppDispatch();

  const { id } = useParams<'id'>();

  useEffect(() => {
    dispatch(getEntity(id!));
  }, []);

  const budgetEntity = useAppSelector(state => state.budget.entity);
  return (
    <Row>
      <Col md="8">
        <h2 data-cy="budgetDetailsHeading">
          <Translate contentKey="jhrustApp.budget.detail.title">Budget</Translate>
        </h2>
        <dl className="jh-entity-details">
          <dt>
            <span id="id">
              <Translate contentKey="global.field.id">ID</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.id}</dd>
          <dt>
            <span id="name">
              <Translate contentKey="jhrustApp.budget.name">Name</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.name}</dd>
          <dt>
            <span id="amount">
              <Translate contentKey="jhrustApp.budget.amount">Amount</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.amount}</dd>
          <dt>
            <span id="budgetPeriod">
              <Translate contentKey="jhrustApp.budget.budgetPeriod">Budget Period</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.budgetPeriod}</dd>
          <dt>
            <span id="startDate">
              <Translate contentKey="jhrustApp.budget.startDate">Start Date</Translate>
            </span>
          </dt>
          <dd>
            {budgetEntity.startDate ? <TextFormat value={budgetEntity.startDate} type="date" format={APP_LOCAL_DATE_FORMAT} /> : null}
          </dd>
          <dt>
            <span id="endDate">
              <Translate contentKey="jhrustApp.budget.endDate">End Date</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.endDate ? <TextFormat value={budgetEntity.endDate} type="date" format={APP_LOCAL_DATE_FORMAT} /> : null}</dd>
          <dt>
            <span id="alertThresholdPercent">
              <Translate contentKey="jhrustApp.budget.alertThresholdPercent">Alert Threshold Percent</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.alertThresholdPercent}</dd>
          <dt>
            <span id="notifyEnabled">
              <Translate contentKey="jhrustApp.budget.notifyEnabled">Notify Enabled</Translate>
            </span>
          </dt>
          <dd>{budgetEntity.notifyEnabled ? 'true' : 'false'}</dd>
          <dt>
            <Translate contentKey="jhrustApp.budget.category">Category</Translate>
          </dt>
          <dd>{budgetEntity.category ? budgetEntity.category.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.budget.wallet">Wallet</Translate>
          </dt>
          <dd>{budgetEntity.wallet ? budgetEntity.wallet.name : ''}</dd>
          <dt>
            <Translate contentKey="jhrustApp.budget.owner">Owner</Translate>
          </dt>
          <dd>{budgetEntity.owner ? budgetEntity.owner.login : ''}</dd>
        </dl>
        <Button as={Link as any} to="/budget" replace variant="info" data-cy="entityDetailsBackButton">
          <FontAwesomeIcon icon="arrow-left" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.back">Back</Translate>
          </span>
        </Button>
        &nbsp;
        <Button as={Link as any} to={`/budget/${budgetEntity.id}/edit`} replace variant="primary">
          <FontAwesomeIcon icon="pencil-alt" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.edit">Edit</Translate>
          </span>
        </Button>
      </Col>
    </Row>
  );
};

export default BudgetDetail;
