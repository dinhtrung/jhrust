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

const transactionPageUrl = '/transaction';
const transactionSample = {
  amount: 6162.85,
  transactionDate: '2026-12-29T21:38:38.984Z',
  excludeReport: false,
  transactionType: 'unrealistic',
};

const transactionApiUrl = '/api/transactions';

const entitiesRequest = (page: import('@playwright/test').Page) =>
  page.waitForResponse(response => new URL(response.url()).pathname === transactionApiUrl && response.request().method() === 'GET');

test.describe('Transaction e2e test', () => {
  let transaction;

  test.beforeEach(async ({ jhi }) => {
    const { username, password } = jhi.credentials();
    await jhi.login(username, password);
  });

  test.afterEach(async ({ jhi }) => {
    if (transaction) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/transactions/${transaction.id}`,
      });
      transaction = undefined;
    }
  });

  test('Transactions menu should load Transactions page', async ({ page, jhi }) => {
    const response = entitiesRequest(page);
    await page.goto('/');
    await jhi.navbar.clickOnEntityMenuItem('transaction');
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
    await expect(jhi.entity.getEntityHeading('Transaction')).toBeVisible();
    await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);
  });

  test.describe('Transaction page', () => {
    test('should have translated page title', async ({ page, jhi }) => {
      await page.goto(transactionPageUrl);
      await expect(jhi.entity.getEntityHeading('Transaction')).not.toContainText('jhrustApp.transaction.home.title');
    });

    test.describe('create button click', () => {
      test.beforeEach(async ({ page }) => {
        const response = entitiesRequest(page);
        await page.goto(transactionPageUrl);
        await response;
      });

      test('should load create Transaction page', async ({ page, jhi }) => {
        await page.locator(entityCreateButtonSelector).click();
        await expect(page).toHaveURL(url => url.pathname === `${transactionPageUrl}/new`);
        await expect(jhi.entity.getEntityCreateUpdateHeading('Transaction')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);
      });
    });

    test.describe('with existing value', () => {
      test.beforeEach(async ({ page, jhi }) => {
        transaction = await (
          await jhi.authenticatedRequest({
            method: 'POST',
            url: '/api/transactions',
            body: transactionSample,
          })
        ).json();

        await page.route(
          url => url.pathname === transactionApiUrl,
          route =>
            route.fulfill({
              status: 200,
              headers: {
                link: '<http://localhost/api/transactions?page=0&size=20>; rel="last",<http://localhost/api/transactions?page=0&size=20>; rel="first"',
              },
              json: [transaction],
            }),
          { times: 1 },
        );

        // Cypress waited on the stubbed request (cy.wait('@entitiesRequestInternal')); without it the test
        // can act before the row is rendered.
        const stubbedRequest = entitiesRequest(page);
        await page.goto(transactionPageUrl);
        await stubbedRequest;
      });

      test('detail button click should load details Transaction page', async ({ page, jhi }) => {
        await page.locator(entityDetailsButtonSelector).first().click();
        await expect(jhi.entity.getEntityDetailsHeading('transaction')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityDetailsBackButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);
      });

      test('edit button click should load edit Transaction page and go back', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Transaction')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);
      });

      test('edit button click should load edit Transaction page and save', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Transaction')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateSaveButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);
      });

      test('last delete button click should delete instance of Transaction', async ({ page, jhi }) => {
        const deleteRequest = page.waitForResponse(
          response => new URL(response.url()).pathname.startsWith(`${transactionApiUrl}/`) && response.request().method() === 'DELETE',
        );
        const listRequest = entitiesRequest(page);
        await page.locator(entityDeleteButtonSelector).last().click();
        await expect(jhi.entity.getEntityDeleteDialogHeading('transaction')).toBeVisible();
        await page.locator(entityConfirmDeleteButtonSelector).click();
        expect((await deleteRequest).status()).toBe(204);
        expect((await listRequest).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);

        transaction = undefined;
      });
    });
  });

  test.describe('new Transaction page', () => {
    test.beforeEach(async ({ page, jhi }) => {
      await page.goto(transactionPageUrl);
      await page.locator(entityCreateButtonSelector).click();
      await expect(jhi.entity.getEntityCreateUpdateHeading('Transaction')).toBeVisible();
    });

    test('should create an instance of Transaction', async ({ page }) => {
      await page.locator(`[data-cy="note"]`).fill('../fake-data/blob/hipster.txt');
      await expect(page.locator(`[data-cy="note"]`)).toHaveValue(new RegExp('../fake-data/blob/hipster.txt'));

      await page.locator(`[data-cy="amount"]`).fill('21852.77');
      await expect(page.locator(`[data-cy="amount"]`)).toHaveValue('21852.77');

      await page.locator(`[data-cy="transactionDate"]`).fill('2026-12-29T21:26');
      await page.locator(`[data-cy="transactionDate"]`).blur();
      await expect(page.locator(`[data-cy="transactionDate"]`)).toHaveValue('2026-12-29T21:26');

      await page.locator(`[data-cy="currencyCode"]`).fill('UGX');
      await expect(page.locator(`[data-cy="currencyCode"]`)).toHaveValue('UGX');

      await expect(page.locator(`[data-cy="excludeReport"]`)).not.toBeChecked();
      await page.locator(`[data-cy="excludeReport"]`).click();
      await expect(page.locator(`[data-cy="excludeReport"]`)).toBeChecked();

      await page.locator(`[data-cy="transactionType"]`).fill('unto');
      await expect(page.locator(`[data-cy="transactionType"]`)).toHaveValue('unto');

      await page.locator(`[data-cy="transferGroupId"]`).fill('squirm');
      await expect(page.locator(`[data-cy="transferGroupId"]`)).toHaveValue('squirm');

      const postRequest = page.waitForResponse(
        response => new URL(response.url()).pathname === transactionApiUrl && response.request().method() === 'POST',
      );
      const listRequest = entitiesRequest(page);
      await page.locator(entityCreateSaveButtonSelector).click();

      const postResponse = await postRequest;
      expect(postResponse.status()).toBe(201);
      // Best effort: the body is only needed to delete the instance again in afterEach.
      transaction = await postResponse.json().catch(() => undefined);
      expect((await listRequest).status()).toBe(200);
      await expect(page).toHaveURL(url => url.pathname === transactionPageUrl);
    });
  });
});
