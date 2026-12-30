import React, { useEffect } from 'react';
import { Button, Col, Row } from 'react-bootstrap';
import { Translate } from 'react-jhipster';
import { Link, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { useAppDispatch, useAppSelector } from 'app/config/store';

import { getEntity } from './currency.reducer';

export const CurrencyDetail = () => {
  const dispatch = useAppDispatch();

  const { id } = useParams<'id'>();

  useEffect(() => {
    dispatch(getEntity(id!));
  }, []);

  const currencyEntity = useAppSelector(state => state.currency.entity);
  return (
    <Row>
      <Col md="8">
        <h2 data-cy="currencyDetailsHeading">
          <Translate contentKey="jhrustApp.currency.detail.title">Currency</Translate>
        </h2>
        <dl className="jh-entity-details">
          <dt>
            <span id="id">
              <Translate contentKey="global.field.id">ID</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.id}</dd>
          <dt>
            <span id="code">
              <Translate contentKey="jhrustApp.currency.code">Code</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.code}</dd>
          <dt>
            <span id="name">
              <Translate contentKey="jhrustApp.currency.name">Name</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.name}</dd>
          <dt>
            <span id="symbol">
              <Translate contentKey="jhrustApp.currency.symbol">Symbol</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.symbol}</dd>
          <dt>
            <span id="decimalPlaces">
              <Translate contentKey="jhrustApp.currency.decimalPlaces">Decimal Places</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.decimalPlaces}</dd>
          <dt>
            <span id="exchangeRate">
              <Translate contentKey="jhrustApp.currency.exchangeRate">Exchange Rate</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.exchangeRate}</dd>
          <dt>
            <span id="active">
              <Translate contentKey="jhrustApp.currency.active">Active</Translate>
            </span>
          </dt>
          <dd>{currencyEntity.active ? 'true' : 'false'}</dd>
        </dl>
        <Button as={Link as any} to="/currency" replace variant="info" data-cy="entityDetailsBackButton">
          <FontAwesomeIcon icon="arrow-left" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.back">Back</Translate>
          </span>
        </Button>
        &nbsp;
        <Button as={Link as any} to={`/currency/${currencyEntity.id}/edit`} replace variant="primary">
          <FontAwesomeIcon icon="pencil-alt" />{' '}
          <span className="d-none d-md-inline">
            <Translate contentKey="entity.action.edit">Edit</Translate>
          </span>
        </Button>
      </Col>
    </Row>
  );
};

export default CurrencyDetail;
