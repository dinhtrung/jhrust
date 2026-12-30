import {
  entityConfirmDeleteButtonSelector,
  entityCreateButtonSelector,
  entityCreateCancelButtonSelector,
  entityCreateSaveButtonSelector,
  entityDeleteButtonSelector,
  entityDetailsBackButtonSelector,
  entityDetailsButtonSelector,
  entityEditButtonSelector,
  entityTableSelector,
} from '../../support/entity';
import { expect, test } from '../../support/fixtures';

const recurringTransactionPageUrl = '/recurring-transaction';
const recurringTransactionSample = {
  name: 'notwithstanding king ew',
  amount: 25152.37,
  frequency: 'ack inculcate',
  intervalCount: 12310,
  nextRunDate: '2026-12-29',
  active: true,
};

const recurringTransactionApiUrl = '/api/recurring-transactions';

const entitiesRequest = (page: import('@playwright/test').Page) =>
  page.waitForResponse(
    response => new URL(response.url()).pathname === recurringTransactionApiUrl && response.request().method() === 'GET',
  );

test.describe('RecurringTransaction e2e test', () => {
  let recurringTransaction;
  let category;
  let wallet;

  test.beforeEach(async ({ jhi }) => {
    const { username, password } = jhi.credentials();
    await jhi.login(username, password);
  });

  test.beforeEach(async ({ jhi }) => {
    // create an instance at the required relationship entity:
    category = await (
      await jhi.authenticatedRequest({
        method: 'POST',
        url: '/api/categories',
        body: { name: 'after', categoryType: 'forage all', icon: 'kinase eek', color: 'turquoise', sortOrder: 3321, archived: true },
      })
    ).json();
    // create an instance at the required relationship entity:
    wallet = await (
      await jhi.authenticatedRequest({
        method: 'POST',
        url: '/api/wallets',
        body: {
          name: 'intermix meanwhile unusual',
          walletType: 'explode huff',
          currencyCode: 'FJD',
          initialBalance: 2645.59,
          currentBalance: 7913.51,
          creditLimit: 30672.24,
          statementDay: 18,
          paymentDueDay: 5,
          icon: 'powerful prohibition',
          color: 'maroon',
          excludeFromReport: false,
          archived: false,
        },
      })
    ).json();
  });

  test.beforeEach(async ({ page }) => {
    // Simulate relationships api for better performance and reproducibility.
    // A url predicate rather than a glob: a glob's wildcards would close the "Disabled due to
    // incompatibility" block comment that wraps this section when the create test is skipped.
    await page.route(
      url => url.pathname === '/api/categories',
      route => route.fulfill({ status: 200, json: [category].filter(Boolean) }),
    );
    // A url predicate rather than a glob: a glob's wildcards would close the "Disabled due to
    // incompatibility" block comment that wraps this section when the create test is skipped.
    await page.route(
      url => url.pathname === '/api/wallets',
      route => route.fulfill({ status: 200, json: [wallet].filter(Boolean) }),
    );
    // A url predicate rather than a glob: a glob's wildcards would close the "Disabled due to
    // incompatibility" block comment that wraps this section when the create test is skipped.
    await page.route(
      url => url.pathname === '/api/users',
      route => route.fulfill({ status: 200, json: [].filter(Boolean) }),
    );
  });

  test.afterEach(async ({ jhi }) => {
    if (recurringTransaction) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/recurring-transactions/${recurringTransaction.id}`,
      });
      recurringTransaction = undefined;
    }
  });

  test.afterEach(async ({ jhi }) => {
    if (category) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/categories/${category.id}`,
      });
      category = undefined;
    }
    if (wallet) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/wallets/${wallet.id}`,
      });
      wallet = undefined;
    }
  });

  test('RecurringTransactions menu should load RecurringTransactions page', async ({ page, jhi }) => {
    const response = entitiesRequest(page);
    await page.goto('/');
    await jhi.navbar.clickOnEntityMenuItem('recurring-transaction');
    // Chrome drops the response body once the page navigates, unlike the cypress proxy, so the table
    // assertion is only made when the payload is still readable.
    const body = (await (await response).json().catch(() => undefined)) as unknown[] | undefined;
    if (Array.isArray(body)) {
      if (body.length === 0) {
        await expect(page.locator(entityTableSelector)).toHaveCount(0);
      } else {
        // The clients render one entityTable element per row, so match the first one.
        await expect(page.locator(entityTableSelector).first()).toBeVisible();
      }
    }
    await expect(jhi.entity.getEntityHeading('RecurringTransaction')).toBeVisible();
    await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);
  });

  test.describe('RecurringTransaction page', () => {
    test('should have translated page title', async ({ page, jhi }) => {
      await page.goto(recurringTransactionPageUrl);
      await expect(jhi.entity.getEntityHeading('RecurringTransaction')).not.toContainText('jhrustApp.recurringTransaction.home.title');
    });

    test.describe('create button click', () => {
      test.beforeEach(async ({ page }) => {
        const response = entitiesRequest(page);
        await page.goto(recurringTransactionPageUrl);
        await response;
      });

      test('should load create RecurringTransaction page', async ({ page, jhi }) => {
        await page.locator(entityCreateButtonSelector).click();
        await expect(page).toHaveURL(url => url.pathname === `${recurringTransactionPageUrl}/new`);
        await expect(jhi.entity.getEntityCreateUpdateHeading('RecurringTransaction')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);
      });
    });

    test.describe('with existing value', () => {
      test.beforeEach(async ({ page, jhi }) => {
        recurringTransaction = await (
          await jhi.authenticatedRequest({
            method: 'POST',
            url: '/api/recurring-transactions',
            body: {
              ...recurringTransactionSample,
              category,
              wallet,
            },
          })
        ).json();

        await page.route(
          url => url.pathname === recurringTransactionApiUrl,
          route =>
            route.fulfill({
              status: 200,
              headers: {
                link: '<http://localhost/api/recurring-transactions?page=0&size=20>; rel="last",<http://localhost/api/recurring-transactions?page=0&size=20>; rel="first"',
              },
              json: [recurringTransaction],
            }),
          { times: 1 },
        );

        // Cypress waited on the stubbed request (cy.wait('@entitiesRequestInternal')); without it the test
        // can act before the row is rendered.
        const stubbedRequest = entitiesRequest(page);
        await page.goto(recurringTransactionPageUrl);
        await stubbedRequest;
      });

      test('detail button click should load details RecurringTransaction page', async ({ page, jhi }) => {
        await page.locator(entityDetailsButtonSelector).first().click();
        await expect(jhi.entity.getEntityDetailsHeading('recurringTransaction')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityDetailsBackButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);
      });

      test('edit button click should load edit RecurringTransaction page and go back', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('RecurringTransaction')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);
      });

      test('edit button click should load edit RecurringTransaction page and save', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('RecurringTransaction')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateSaveButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);
      });

      test('last delete button click should delete instance of RecurringTransaction', async ({ page, jhi }) => {
        const deleteRequest = page.waitForResponse(
          response =>
            new URL(response.url()).pathname.startsWith(`${recurringTransactionApiUrl}/`) && response.request().method() === 'DELETE',
        );
        const listRequest = entitiesRequest(page);
        await page.locator(entityDeleteButtonSelector).last().click();
        await expect(jhi.entity.getEntityDeleteDialogHeading('recurringTransaction')).toBeVisible();
        await page.locator(entityConfirmDeleteButtonSelector).click();
        expect((await deleteRequest).status()).toBe(204);
        expect((await listRequest).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);

        recurringTransaction = undefined;
      });
    });
  });

  test.describe('new RecurringTransaction page', () => {
    test.beforeEach(async ({ page, jhi }) => {
      await page.goto(recurringTransactionPageUrl);
      await page.locator(entityCreateButtonSelector).click();
      await expect(jhi.entity.getEntityCreateUpdateHeading('RecurringTransaction')).toBeVisible();
    });

    test('should create an instance of RecurringTransaction', async ({ page }) => {
      await page.locator(`[data-cy="name"]`).fill('legging which meanwhile');
      await expect(page.locator(`[data-cy="name"]`)).toHaveValue('legging which meanwhile');

      await page.locator(`[data-cy="amount"]`).fill('17062.55');
      await expect(page.locator(`[data-cy="amount"]`)).toHaveValue('17062.55');

      await page.locator(`[data-cy="frequency"]`).fill('yuck husband retool');
      await expect(page.locator(`[data-cy="frequency"]`)).toHaveValue('yuck husband retool');

      await page.locator(`[data-cy="intervalCount"]`).fill('12695');
      await expect(page.locator(`[data-cy="intervalCount"]`)).toHaveValue('12695');

      await page.locator(`[data-cy="nextRunDate"]`).fill('2026-12-29');
      await page.locator(`[data-cy="nextRunDate"]`).blur();
      await expect(page.locator(`[data-cy="nextRunDate"]`)).toHaveValue('2026-12-29');

      await expect(page.locator(`[data-cy="active"]`)).not.toBeChecked();
      await page.locator(`[data-cy="active"]`).click();
      await expect(page.locator(`[data-cy="active"]`)).toBeChecked();

      await page.locator(`[data-cy="note"]`).fill('../fake-data/blob/hipster.txt');
      await expect(page.locator(`[data-cy="note"]`)).toHaveValue(new RegExp('../fake-data/blob/hipster.txt'));

      await page.locator(`[data-cy="category"]`).selectOption({ index: 1 });
      await page.locator(`[data-cy="wallet"]`).selectOption({ index: 1 });

      const postRequest = page.waitForResponse(
        response => new URL(response.url()).pathname === recurringTransactionApiUrl && response.request().method() === 'POST',
      );
      const listRequest = entitiesRequest(page);
      await page.locator(entityCreateSaveButtonSelector).click();

      const postResponse = await postRequest;
      expect(postResponse.status()).toBe(201);
      // Best effort: the body is only needed to delete the instance again in afterEach.
      recurringTransaction = await postResponse.json().catch(() => undefined);
      expect((await listRequest).status()).toBe(200);
      await expect(page).toHaveURL(url => url.pathname === recurringTransactionPageUrl);
    });
  });
});
