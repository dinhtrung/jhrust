import React, { useEffect } from 'react';
import { Button, Col, FormText, Row } from 'react-bootstrap';
import { Translate, ValidatedField, ValidatedForm, isNumber, translate } from 'react-jhipster';
import { Link, useNavigate, useParams } from 'react-router';

import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';

import { useAppDispatch, useAppSelector } from 'app/config/store';
import { getEntities as getCategories } from 'app/entities/category/category.reducer';
import { getEntities as getWallets } from 'app/entities/wallet/wallet.reducer';
import { getUsers } from 'app/modules/administration/user-management/user-management.reducer';

import { createEntity, getEntity, reset, updateEntity } from './recurring-transaction.reducer';

export const RecurringTransactionUpdate = () => {
  const dispatch = useAppDispatch();

  const navigate = useNavigate();

  const { id } = useParams<'id'>();
  const isNew = id === undefined;

  const categories = useAppSelector(state => state.category.entities);
  const wallets = useAppSelector(state => state.wallet.entities);
  const users = useAppSelector(state => state.userManagement.users);
  const recurringTransactionEntity = useAppSelector(state => state.recurringTransaction.entity);
  const loading = useAppSelector(state => state.recurringTransaction.loading);
  const updating = useAppSelector(state => state.recurringTransaction.updating);
  const updateSuccess = useAppSelector(state => state.recurringTransaction.updateSuccess);

  const handleClose = () => {
    navigate(`/recurring-transaction${location.search}`);
  };

  useEffect(() => {
    if (isNew) {
      dispatch(reset());
    } else {
      dispatch(getEntity(id));
    }

    dispatch(getCategories({}));
    dispatch(getWallets({}));
    dispatch(getUsers({}));
  }, []);

  useEffect(() => {
    if (updateSuccess) {
      handleClose();
    }
  }, [updateSuccess]);

  const saveEntity = values => {
    if (values.amount !== undefined && typeof values.amount !== 'number') {
      values.amount = Number(values.amount);
    }
    if (values.intervalCount !== undefined && typeof values.intervalCount !== 'number') {
      values.intervalCount = Number(values.intervalCount);
    }

    const entity = {
      ...recurringTransactionEntity,
      ...values,
      category: categories.find(it => it.id.toString() === values.category?.toString()),
      wallet: wallets.find(it => it.id.toString() === values.wallet?.toString()),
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
          ...recurringTransactionEntity,
          category: recurringTransactionEntity?.category?.id,
          wallet: recurringTransactionEntity?.wallet?.id,
          owner: recurringTransactionEntity?.owner?.id,
        };

  return (
    <div>
      <Row className="justify-content-center">
        <Col md="8">
          <h2 id="jhrustApp.recurringTransaction.home.createOrEditLabel" data-cy="RecurringTransactionCreateUpdateHeading">
            <Translate contentKey="jhrustApp.recurringTransaction.home.createOrEditLabel">Create or edit a RecurringTransaction</Translate>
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
                  id="recurring-transaction-id"
                  label={translate('global.field.id')}
                  validate={{ required: true }}
                />
              )}
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.name')}
                id="recurring-transaction-name"
                name="name"
                data-cy="name"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  maxLength: { value: 120, message: translate('entity.validation.maxlength', { max: 120 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.amount')}
                id="recurring-transaction-amount"
                name="amount"
                data-cy="amount"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  validate: v => isNumber(v) || translate('entity.validation.number'),
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.frequency')}
                id="recurring-transaction-frequency"
                name="frequency"
                data-cy="frequency"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  maxLength: { value: 20, message: translate('entity.validation.maxlength', { max: 20 }) },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.intervalCount')}
                id="recurring-transaction-intervalCount"
                name="intervalCount"
                data-cy="intervalCount"
                type="text"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                  min: { value: 1, message: translate('entity.validation.min', { min: 1 }) },
                  validate: v => isNumber(v) || translate('entity.validation.number'),
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.nextRunDate')}
                id="recurring-transaction-nextRunDate"
                name="nextRunDate"
                data-cy="nextRunDate"
                type="date"
                validate={{
                  required: { value: true, message: translate('entity.validation.required') },
                }}
              />
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.active')}
                id="recurring-transaction-active"
                name="active"
                data-cy="active"
                check
                type="checkbox"
              />
              <ValidatedField
                label={translate('jhrustApp.recurringTransaction.note')}
                id="recurring-transaction-note"
                name="note"
                data-cy="note"
                type="textarea"
              />
              <ValidatedField
                id="recurring-transaction-category"
                name="category"
                data-cy="category"
                label={translate('jhrustApp.recurringTransaction.category')}
                type="select"
                required
              >
                <option value="" key="0" />
                {categories
                  ? categories.map(otherEntity => (
                      <option value={otherEntity.id} key={otherEntity.id}>
                        {otherEntity.name}
                      </option>
                    ))
                  : null}
              </ValidatedField>
              <FormText>
                <Translate contentKey="entity.validation.required">This field is required.</Translate>
              </FormText>
              <ValidatedField
                id="recurring-transaction-wallet"
                name="wallet"
                data-cy="wallet"
                label={translate('jhrustApp.recurringTransaction.wallet')}
                type="select"
                required
              >
                <option value="" key="0" />
                {wallets
                  ? wallets.map(otherEntity => (
                      <option value={otherEntity.id} key={otherEntity.id}>
                        {otherEntity.name}
                      </option>
                    ))
                  : null}
              </ValidatedField>
              <FormText>
                <Translate contentKey="entity.validation.required">This field is required.</Translate>
              </FormText>
              <ValidatedField
                id="recurring-transaction-owner"
                name="owner"
                data-cy="owner"
                label={translate('jhrustApp.recurringTransaction.owner')}
                type="select"
              >
                <option value="" key="0" />
                {users
                  ? users.map(otherEntity => (
                      <option value={otherEntity.id} key={otherEntity.id}>
                        {otherEntity.login}
                      </option>
                    ))
                  : null}
              </ValidatedField>
              <Button
                as={Link as any}
                id="cancel-save"
                data-cy="entityCreateCancelButton"
                to="/recurring-transaction"
                replace
                variant="info"
              >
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

export default RecurringTransactionUpdate;
