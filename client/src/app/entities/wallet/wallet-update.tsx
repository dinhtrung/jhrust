import React, { useEffect } from 'react';
import { Button, Col, Row } from 'react-bootstrap';
import { Translate, ValidatedField, ValidatedForm, isNumber, translate } from 'react-jhipster';
import { Link, useNavigate, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { useAppDispatch, useAppSelector } from 'app/config/store';
import { getUsers } from 'app/modules/administration/user-management/user-management.reducer';

import { createEntity, getEntity, reset, updateEntity } from './wallet.reducer';

export const WalletUpdate = () => {
  const dispatch = useAppDispatch();

  const navigate = useNavigate();

  const { id } = useParams<'id'>();
  const isNew = id === undefined;

  const users = useAppSelector(state => state.userManagement.users);
  const walletEntity = useAppSelector(state => state.wallet.entity);
  const loading = useAppSelector(state => state.wallet.loading);
  const updating = useAppSelector(state => state.wallet.updating);
  const updateSuccess = useAppSelector(state => state.wallet.updateSuccess);

  const handleClose = () => {
    navigate(`/wallet${location.search}`);
  };

  useEffect(() => {
    if (isNew) {
      dispatch(reset());
    } else {
      dispatch(getEntity(id));
    }

    dispatch(getUsers({}));
  }, []);

  useEffect(() => {
    if (updateSuccess) {
      handleClose();
    }
  }, [updateSuccess]);

  const saveEntity = values => {
    if (values.initialBalance !== undefined && typeof values.initialBalance !== 'number') {
      values.initialBalance = Number(values.initialBalance);
    }
    if (values.currentBalance !== undefined && typeof values.currentBalance !== 'number') {
      values.currentBalance = Number(values.currentBalance);
    }
    if (values.creditLimit !== undefined && typeof values.creditLimit !== 'number') {
      values.creditLimit = Number(values.creditLimit);
    }
    if (values.statementDay !== undefined && typeof values.statementDay !== 'number') {
      values.statementDay = Number(values.statementDay);
    }
    if (values.paymentDueDay !== undefined && typeof values.paymentDueDay !== 'number') {
      values.paymentDueDay = Number(values.paymentDueDay);
    }

    const entity = {
      ...walletEntity,
      ...values,
      owner: users.find(it => it.id.toString() === values.owner?.toString()),
    };

    if (isNew) {
      dispatch(createEntity(entity));
    } else {
      dispatch(updateEntity(entity));
    }
  };

  const defaultValues = () =>
    isNew
      ? {}
      : {
          ...walletEntity,
          owner: walletEntity?.owner?.id,
        };

  return (
    <div>
      <Row className="justify-content-center">
        <Col md="8">
          <h2 id="jhrustApp.wallet.home.createOrEditLabel" data-cy="WalletCreateUpdateHeading">
            <Translate contentKey="jhrustApp.wallet.home.createOrEditLabel">Create or edit a Wallet</Translate>
          </h2>
        </Col>
      </Row>
      <Row className="justify-content-center">
        <Col md="8">
          {loading ? (
            <p>Loading...</p>
          ) : (
            <ValidatedForm mode="all" defaultValues={defaultValues()} onSubmit={saveEntity}>
              {!isNew && (
                <ValidatedField
                  name="id"
                  required
                  readOnly
                  id="wallet-id"
                  label={translate('global.field.id')}
                  validate={{ required: true }}
                />
              )}
              <ValidatedField
                label={translate('jhrustApp.wallet.name')}
                id="wallet-name"
                name="name"
                data-cy="name"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  minLength: { value: 1, message: translate('entity.validation.minlength', { min: 1 }) },
                  maxLength: { value: 100, message: translate('entity.validation.maxlength', { max: 100 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.walletType')}
                id="wallet-walletType"
                name="walletType"
                data-cy="walletType"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  maxLength: { value: 20, message: translate('entity.validation.maxlength', { max: 20 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.currencyCode')}
                id="wallet-currencyCode"
                name="currencyCode"
                data-cy="currencyCode"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  minLength: { value: 3, message: translate('entity.validation.minlength', { min: 3 }) },
                  maxLength: { value: 3, message: translate('entity.validation.maxlength', { max: 3 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.initialBalance')}
                id="wallet-initialBalance"
                name="initialBalance"
                data-cy="initialBalance"
                type="text"
                validate={{
                  min: { value: 0, message: translate('entity.validation.min', { min: 0 }) },
                  validate: v => isNumber(v) || translate('entity.validation.number'),
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.currentBalance')}
                id="wallet-currentBalance"
                name="currentBalance"
                data-cy="currentBalance"
                type="text"
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.creditLimit')}
                id="wallet-creditLimit"
                name="creditLimit"
                data-cy="creditLimit"
                type="text"
                validate={{
                  min: { value: 0, message: translate('entity.validation.min', { min: 0 }) },
                  validate: v => isNumber(v) || translate('entity.validation.number'),
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.statementDay')}
                id="wallet-statementDay"
                name="statementDay"
                data-cy="statementDay"
                type="text"
                validate={{
                  min: { value: 1, message: translate('entity.validation.min', { min: 1 }) },
                  max: { value: 31, message: translate('entity.validation.max', { max: 31 }) },
                  validate: v => isNumber(v) || translate('entity.validation.number'),
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.paymentDueDay')}
                id="wallet-paymentDueDay"
                name="paymentDueDay"
                data-cy="paymentDueDay"
                type="text"
                validate={{
                  min: { value: 1, message: translate('entity.validation.min', { min: 1 }) },
                  max: { value: 31, message: translate('entity.validation.max', { max: 31 }) },
                  validate: v => isNumber(v) || translate('entity.validation.number'),
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.icon')}
                id="wallet-icon"
                name="icon"
                data-cy="icon"
                type="text"
                validate={{
                  maxLength: { value: 60, message: translate('entity.validation.maxlength', { max: 60 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.color')}
                id="wallet-color"
                name="color"
                data-cy="color"
                type="text"
                validate={{
                  maxLength: { value: 20, message: translate('entity.validation.maxlength', { max: 20 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.excludeFromReport')}
                id="wallet-excludeFromReport"
                name="excludeFromReport"
                data-cy="excludeFromReport"
                check
                type="checkbox"
              />
              <ValidatedField
                label={translate('jhrustApp.wallet.archived')}
                id="wallet-archived"
                name="archived"
                data-cy="archived"
                check
                type="checkbox"
              />
              <ValidatedField id="wallet-owner" name="owner" data-cy="owner" label={translate('jhrustApp.wallet.owner')} type="select">
                <option value="" key="0" />
                {users
                  ? users.map(otherEntity => (
                      <option value={otherEntity.id} key={otherEntity.id}>
                        {otherEntity.login}
                      </option>
                    ))
                  : null}
              </ValidatedField>
              <Button as={Link as any} id="cancel-save" data-cy="entityCreateCancelButton" to="/wallet" replace variant="info">
                <FontAwesomeIcon icon="arrow-left" />
                &nbsp;
                <span className="d-none d-md-inline">
                  <Translate contentKey="entity.action.back">Back</Translate>
                </span>
              </Button>
              &nbsp;
              <Button variant="primary" id="save-entity" data-cy="entityCreateSaveButton" type="submit" disabled={updating}>
                <FontAwesomeIcon icon="save" />
                &nbsp;
                <Translate contentKey="entity.action.save">Save</Translate>
              </Button>
            </ValidatedForm>
          )}
        </Col>
      </Row>
    </div>
  );
};

export default WalletUpdate;
