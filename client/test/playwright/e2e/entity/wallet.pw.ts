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

const walletPageUrl = '/wallet';
const walletSample = {
  name: 'considering sparse',
  walletType: 'who tinted',
  currencyCode: 'TMT',
  excludeFromReport: false,
  archived: false,
};

const walletApiUrl = '/api/wallets';

const entitiesRequest = (page: import('@playwright/test').Page) =>
  page.waitForResponse(response => new URL(response.url()).pathname === walletApiUrl && response.request().method() === 'GET');

test.describe('Wallet e2e test', () => {
  let wallet;

  test.beforeEach(async ({ jhi }) => {
    const { username, password } = jhi.credentials();
    await jhi.login(username, password);
  });

  test.afterEach(async ({ jhi }) => {
    if (wallet) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/wallets/${wallet.id}`,
      });
      wallet = undefined;
    }
  });

  test('Wallets menu should load Wallets page', async ({ page, jhi }) => {
    const response = entitiesRequest(page);
    await page.goto('/');
    await jhi.navbar.clickOnEntityMenuItem('wallet');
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
    await expect(jhi.entity.getEntityHeading('Wallet')).toBeVisible();
    await expect(page).toHaveURL(url => url.pathname === walletPageUrl);
  });

  test.describe('Wallet page', () => {
    test('should have translated page title', async ({ page, jhi }) => {
      await page.goto(walletPageUrl);
      await expect(jhi.entity.getEntityHeading('Wallet')).not.toContainText('jhrustApp.wallet.home.title');
    });

    test.describe('create button click', () => {
      test.beforeEach(async ({ page }) => {
        const response = entitiesRequest(page);
        await page.goto(walletPageUrl);
        await response;
      });

      test('should load create Wallet page', async ({ page, jhi }) => {
        await page.locator(entityCreateButtonSelector).click();
        await expect(page).toHaveURL(url => url.pathname === `${walletPageUrl}/new`);
        await expect(jhi.entity.getEntityCreateUpdateHeading('Wallet')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === walletPageUrl);
      });
    });

    test.describe('with existing value', () => {
      test.beforeEach(async ({ page, jhi }) => {
        wallet = await (
          await jhi.authenticatedRequest({
            method: 'POST',
            url: '/api/wallets',
            body: walletSample,
          })
        ).json();

        await page.route(
          url => url.pathname === walletApiUrl,
          route =>
            route.fulfill({
              status: 200,
              headers: {
                link: '<http://localhost/api/wallets?page=0&size=20>; rel="last",<http://localhost/api/wallets?page=0&size=20>; rel="first"',
              },
              json: [wallet],
            }),
          { times: 1 },
        );

        // Cypress waited on the stubbed request (cy.wait('@entitiesRequestInternal')); without it the test
        // can act before the row is rendered.
        const stubbedRequest = entitiesRequest(page);
        await page.goto(walletPageUrl);
        await stubbedRequest;
      });

      test('detail button click should load details Wallet page', async ({ page, jhi }) => {
        await page.locator(entityDetailsButtonSelector).first().click();
        await expect(jhi.entity.getEntityDetailsHeading('wallet')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityDetailsBackButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === walletPageUrl);
      });

      test('edit button click should load edit Wallet page and go back', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Wallet')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === walletPageUrl);
      });

      test('edit button click should load edit Wallet page and save', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Wallet')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateSaveButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === walletPageUrl);
      });

      test('last delete button click should delete instance of Wallet', async ({ page, jhi }) => {
        const deleteRequest = page.waitForResponse(
          response => new URL(response.url()).pathname.startsWith(`${walletApiUrl}/`) && response.request().method() === 'DELETE',
        );
        const listRequest = entitiesRequest(page);
        await page.locator(entityDeleteButtonSelector).last().click();
        await expect(jhi.entity.getEntityDeleteDialogHeading('wallet')).toBeVisible();
        await page.locator(entityConfirmDeleteButtonSelector).click();
        expect((await deleteRequest).status()).toBe(204);
        expect((await listRequest).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === walletPageUrl);

        wallet = undefined;
      });
    });
  });

  test.describe('new Wallet page', () => {
    test.beforeEach(async ({ page, jhi }) => {
      await page.goto(walletPageUrl);
      await page.locator(entityCreateButtonSelector).click();
      await expect(jhi.entity.getEntityCreateUpdateHeading('Wallet')).toBeVisible();
    });

    test('should create an instance of Wallet', async ({ page }) => {
      await page.locator(`[data-cy="name"]`).fill('handful as');
      await expect(page.locator(`[data-cy="name"]`)).toHaveValue('handful as');

      await page.locator(`[data-cy="walletType"]`).fill('definitive reclassif');
      await expect(page.locator(`[data-cy="walletType"]`)).toHaveValue('definitive reclassif');

      await page.locator(`[data-cy="currencyCode"]`).fill('UGX');
      await expect(page.locator(`[data-cy="currencyCode"]`)).toHaveValue('UGX');

      await page.locator(`[data-cy="initialBalance"]`).fill('14201.37');
      await expect(page.locator(`[data-cy="initialBalance"]`)).toHaveValue('14201.37');

      await page.locator(`[data-cy="currentBalance"]`).fill('7453.71');
      await expect(page.locator(`[data-cy="currentBalance"]`)).toHaveValue('7453.71');

      await page.locator(`[data-cy="creditLimit"]`).fill('1313.93');
      await expect(page.locator(`[data-cy="creditLimit"]`)).toHaveValue('1313.93');

      await page.locator(`[data-cy="statementDay"]`).fill('23');
      await expect(page.locator(`[data-cy="statementDay"]`)).toHaveValue('23');

      await page.locator(`[data-cy="paymentDueDay"]`).fill('2');
      await expect(page.locator(`[data-cy="paymentDueDay"]`)).toHaveValue('2');

      await page.locator(`[data-cy="icon"]`).fill('reboot scarification');
      await expect(page.locator(`[data-cy="icon"]`)).toHaveValue('reboot scarification');

      await page.locator(`[data-cy="color"]`).fill('green');
      await expect(page.locator(`[data-cy="color"]`)).toHaveValue('green');

      await expect(page.locator(`[data-cy="excludeFromReport"]`)).not.toBeChecked();
      await page.locator(`[data-cy="excludeFromReport"]`).click();
      await expect(page.locator(`[data-cy="excludeFromReport"]`)).toBeChecked();

      await expect(page.locator(`[data-cy="archived"]`)).not.toBeChecked();
      await page.locator(`[data-cy="archived"]`).click();
      await expect(page.locator(`[data-cy="archived"]`)).toBeChecked();

      const postRequest = page.waitForResponse(
        response => new URL(response.url()).pathname === walletApiUrl && response.request().method() === 'POST',
      );
      const listRequest = entitiesRequest(page);
      await page.locator(entityCreateSaveButtonSelector).click();

      const postResponse = await postRequest;
      expect(postResponse.status()).toBe(201);
      // Best effort: the body is only needed to delete the instance again in afterEach.
      wallet = await postResponse.json().catch(() => undefined);
      expect((await listRequest).status()).toBe(200);
      await expect(page).toHaveURL(url => url.pathname === walletPageUrl);
    });
  });
});
