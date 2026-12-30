import React, { useEffect } from 'react';
import { Button, Col, Row } from 'react-bootstrap';
import { Translate } from 'react-jhipster';
import { Link, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { useAppDispatch, useAppSelector } from 'app/config/store';

import { getEntity } from './wallet.reducer';

export const WalletDetail = () => {
  const dispatch = useAppDispatch();

  const { id } = useParams<'id'>();

  useEffect(() => {
    dispatch(getEntity(id!));
  }, []);

  const walletEntity = useAppSelector(state => state.wallet.entity);
  return (
    <Row>
      <Col md="8">
        <h2 data-cy="walletDetailsHeading">
          <Translate contentKey="jhrustApp.wallet.detail.title">Wallet</Translate>
        </h2>
        <dl className="jh-entity-details">
          <dt>
            <span id="id">
              <Translate contentKey="global.field.id">ID</Translate>
            </span>
          </dt>
          <dd>{walletEntity.id}</dd>
          <dt>
            <span id="name">
              <Translate contentKey="jhrustApp.wallet.name">Name</Translate>
            </span>
          </dt>
          <dd>{walletEntity.name}</dd>
          <dt>
            <span id="walletType">
              <Translate contentKey="jhrustApp.wallet.walletType">Wallet Type</Translate>
            </span>
          </dt>
          <dd>{walletEntity.walletType}</dd>
          <dt>
            <span id="currencyCode">
              <Translate contentKey="jhrustApp.wallet.currencyCode">Currency Code</Translate>
            </span>
          </dt>
          <dd>{walletEntity.currencyCode}</dd>
          <dt>
            <span id="initialBalance">
              <Translate contentKey="jhrustApp.wallet.initialBalance">Initial Balance</Translate>
            </span>
          </dt>
          <dd>{walletEntity.initialBalance}</dd>
          <dt>
            <span id="currentBalance">
              <Translate contentKey="jhrustApp.wallet.currentBalance">Current Balance</Translate>
            </span>
          </dt>
          <dd>{walletEntity.currentBalance}</dd>
          <dt>
            <span id="creditLimit">
              <Translate contentKey="jhrustApp.wallet.creditLimit">Credit Limit</Translate>
            </span>
          </dt>
          <dd>{walletEntity.creditLimit}</dd>
          <dt>
            <span id="statementDay">
              <Translate contentKey="jhrustApp.wallet.statementDay">Statement Day</Translate>
            </span>
          </dt>
          <dd>{walletEntity.statementDay}</dd>
          <dt>
            <span id="paymentDueDay">
              <Translate contentKey="jhrustApp.wallet.paymentDueDay">Payment Due Day</Translate>
            </span>
          </dt>
          <dd>{walletEntity.paymentDueDay}</dd>
          <dt>
            <span id="icon">
              <Translate contentKey="jhrustApp.wallet.icon">Icon</Translate>
            </span>
          </dt>
          <dd>{walletEntity.icon}</dd>
          <dt>
            <span id="color">
              <Translate contentKey="jhrustApp.wallet.color">Color</Translate>
            </span>
          </dt>
          <dd>{walletEntity.color}</dd>
          <dt>
            <span id="excludeFromReport">
              <Translate contentKey="jhrustApp.wallet.excludeFromReport">Exclude From Report</Translate>
            </span>
          </dt>
          <dd>{walletEntity.excludeFromReport ? 'true' : 'false'}</dd>
          <dt>
            <span id="archived">
              <Translate contentKey="jhrustApp.wallet.archived">Archived</Translate>
            </span>
          </dt>
          <dd>{walletEntity.archived ? 'true' : 'false'}</dd>
          <dt>
            <Translate contentKey="jhrustApp.wallet.owner">Owner</Translate>
          </dt>
          <dd>{walletEntity.owner ? walletEntity.owner.login : ''}</dd>
        </dl>
        <Button as={Link as any} to="/wallet" replace variant="info" data-cy="entityDetailsBackButton">
          <FontAwesomeIcon icon="arrow-left" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.back">Back</Translate>
          </span>
        </Button>
        &nbsp;
        <Button as={Link as any} to={`/wallet/${walletEntity.id}/edit`} replace variant="primary">
          <FontAwesomeIcon icon="pencil-alt" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.edit">Edit</Translate>
          </span>
        </Button>
      </Col>
    </Row>
  );
};

export default WalletDetail;
