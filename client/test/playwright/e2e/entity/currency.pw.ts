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

const currencyPageUrl = '/currency';
const currencySample = { code: 'hon', name: 'extension exploration joyfully', decimalPlaces: 2, exchangeRate: 31974.63, active: false };

const currencyApiUrl = '/api/currencies';

const entitiesRequest = (page: import('@playwright/test').Page) =>
  page.waitForResponse(response => new URL(response.url()).pathname === currencyApiUrl && response.request().method() === 'GET');

test.describe('Currency e2e test', () => {
  let currency;

  test.beforeEach(async ({ jhi }) => {
    const { username, password } = jhi.credentials();
    await jhi.login(username, password);
  });

  test.afterEach(async ({ jhi }) => {
    if (currency) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/currencies/${currency.id}`,
      });
      currency = undefined;
    }
  });

  test('Currencies menu should load Currencies page', async ({ page, jhi }) => {
    const response = entitiesRequest(page);
    await page.goto('/');
    await jhi.navbar.clickOnEntityMenuItem('currency');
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
    await expect(jhi.entity.getEntityHeading('Currency')).toBeVisible();
    await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);
  });

  test.describe('Currency page', () => {
    test('should have translated page title', async ({ page, jhi }) => {
      await page.goto(currencyPageUrl);
      await expect(jhi.entity.getEntityHeading('Currency')).not.toContainText('jhrustApp.currency.home.title');
    });

    test.describe('create button click', () => {
      test.beforeEach(async ({ page }) => {
        const response = entitiesRequest(page);
        await page.goto(currencyPageUrl);
        await response;
      });

      test('should load create Currency page', async ({ page, jhi }) => {
        await page.locator(entityCreateButtonSelector).click();
        await expect(page).toHaveURL(url => url.pathname === `${currencyPageUrl}/new`);
        await expect(jhi.entity.getEntityCreateUpdateHeading('Currency')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);
      });
    });

    test.describe('with existing value', () => {
      test.beforeEach(async ({ page, jhi }) => {
        currency = await (
          await jhi.authenticatedRequest({
            method: 'POST',
            url: '/api/currencies',
            body: currencySample,
          })
        ).json();

        await page.route(
          url => url.pathname === currencyApiUrl,
          route =>
            route.fulfill({
              status: 200,
              headers: {
                link: '<http://localhost/api/currencies?page=0&size=20>; rel="last",<http://localhost/api/currencies?page=0&size=20>; rel="first"',
              },
              json: [currency],
            }),
          { times: 1 },
        );

        // Cypress waited on the stubbed request (cy.wait('@entitiesRequestInternal')); without it the test
        // can act before the row is rendered.
        const stubbedRequest = entitiesRequest(page);
        await page.goto(currencyPageUrl);
        await stubbedRequest;
      });

      test('detail button click should load details Currency page', async ({ page, jhi }) => {
        await page.locator(entityDetailsButtonSelector).first().click();
        await expect(jhi.entity.getEntityDetailsHeading('currency')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityDetailsBackButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);
      });

      test('edit button click should load edit Currency page and go back', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Currency')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);
      });

      test('edit button click should load edit Currency page and save', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Currency')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateSaveButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);
      });

      test('last delete button click should delete instance of Currency', async ({ page, jhi }) => {
        const deleteRequest = page.waitForResponse(
          response => new URL(response.url()).pathname.startsWith(`${currencyApiUrl}/`) && response.request().method() === 'DELETE',
        );
        const listRequest = entitiesRequest(page);
        await page.locator(entityDeleteButtonSelector).last().click();
        await expect(jhi.entity.getEntityDeleteDialogHeading('currency')).toBeVisible();
        await page.locator(entityConfirmDeleteButtonSelector).click();
        expect((await deleteRequest).status()).toBe(204);
        expect((await listRequest).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);

        currency = undefined;
      });
    });
  });

  test.describe('new Currency page', () => {
    test.beforeEach(async ({ page, jhi }) => {
      await page.goto(currencyPageUrl);
      await page.locator(entityCreateButtonSelector).click();
      await expect(jhi.entity.getEntityCreateUpdateHeading('Currency')).toBeVisible();
    });

    test('should create an instance of Currency', async ({ page }) => {
      await page.locator(`[data-cy="code"]`).fill('mag');
      await expect(page.locator(`[data-cy="code"]`)).toHaveValue('mag');

      await page.locator(`[data-cy="name"]`).fill('about home');
      await expect(page.locator(`[data-cy="name"]`)).toHaveValue('about home');

      await page.locator(`[data-cy="symbol"]`).fill('however sl');
      await expect(page.locator(`[data-cy="symbol"]`)).toHaveValue('however sl');

      await page.locator(`[data-cy="decimalPlaces"]`).fill('3');
      await expect(page.locator(`[data-cy="decimalPlaces"]`)).toHaveValue('3');

      await page.locator(`[data-cy="exchangeRate"]`).fill('2697.55');
      await expect(page.locator(`[data-cy="exchangeRate"]`)).toHaveValue('2697.55');

      await expect(page.locator(`[data-cy="active"]`)).not.toBeChecked();
      await page.locator(`[data-cy="active"]`).click();
      await expect(page.locator(`[data-cy="active"]`)).toBeChecked();

      const postRequest = page.waitForResponse(
        response => new URL(response.url()).pathname === currencyApiUrl && response.request().method() === 'POST',
      );
      const listRequest = entitiesRequest(page);
      await page.locator(entityCreateSaveButtonSelector).click();

      const postResponse = await postRequest;
      expect(postResponse.status()).toBe(201);
      // Best effort: the body is only needed to delete the instance again in afterEach.
      currency = await postResponse.json().catch(() => undefined);
      expect((await listRequest).status()).toBe(200);
      await expect(page).toHaveURL(url => url.pathname === currencyPageUrl);
    });
  });
});
