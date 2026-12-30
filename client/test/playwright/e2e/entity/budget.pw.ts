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

const budgetPageUrl = '/budget';
const budgetSample = { name: 'filthy gee', amount: 11903.14, budgetPeriod: 'international', startDate: '2026-12-29', notifyEnabled: false };

const budgetApiUrl = '/api/budgets';

const entitiesRequest = (page: import('@playwright/test').Page) =>
  page.waitForResponse(response => new URL(response.url()).pathname === budgetApiUrl && response.request().method() === 'GET');

test.describe('Budget e2e test', () => {
  let budget;
  let category;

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
        body: {
          name: 'beside fraudster plus',
          categoryType: 'upwardly equally',
          icon: 'before huge in',
          color: 'purple',
          sortOrder: 9236,
          archived: true,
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
      route => route.fulfill({ status: 200, json: [].filter(Boolean) }),
    );
    // A url predicate rather than a glob: a glob's wildcards would close the "Disabled due to
    // incompatibility" block comment that wraps this section when the create test is skipped.
    await page.route(
      url => url.pathname === '/api/users',
      route => route.fulfill({ status: 200, json: [].filter(Boolean) }),
    );
  });

  test.afterEach(async ({ jhi }) => {
    if (budget) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/budgets/${budget.id}`,
      });
      budget = undefined;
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
  });

  test('Budgets menu should load Budgets page', async ({ page, jhi }) => {
    const response = entitiesRequest(page);
    await page.goto('/');
    await jhi.navbar.clickOnEntityMenuItem('budget');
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
    await expect(jhi.entity.getEntityHeading('Budget')).toBeVisible();
    await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);
  });

  test.describe('Budget page', () => {
    test('should have translated page title', async ({ page, jhi }) => {
      await page.goto(budgetPageUrl);
      await expect(jhi.entity.getEntityHeading('Budget')).not.toContainText('jhrustApp.budget.home.title');
    });

    test.describe('create button click', () => {
      test.beforeEach(async ({ page }) => {
        const response = entitiesRequest(page);
        await page.goto(budgetPageUrl);
        await response;
      });

      test('should load create Budget page', async ({ page, jhi }) => {
        await page.locator(entityCreateButtonSelector).click();
        await expect(page).toHaveURL(url => url.pathname === `${budgetPageUrl}/new`);
        await expect(jhi.entity.getEntityCreateUpdateHeading('Budget')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);
      });
    });

    test.describe('with existing value', () => {
      test.beforeEach(async ({ page, jhi }) => {
        budget = await (
          await jhi.authenticatedRequest({
            method: 'POST',
            url: '/api/budgets',
            body: {
              ...budgetSample,
              category,
            },
          })
        ).json();

        await page.route(
          url => url.pathname === budgetApiUrl,
          route =>
            route.fulfill({
              status: 200,
              headers: {
                link: '<http://localhost/api/budgets?page=0&size=20>; rel="last",<http://localhost/api/budgets?page=0&size=20>; rel="first"',
              },
              json: [budget],
            }),
          { times: 1 },
        );

        // Cypress waited on the stubbed request (cy.wait('@entitiesRequestInternal')); without it the test
        // can act before the row is rendered.
        const stubbedRequest = entitiesRequest(page);
        await page.goto(budgetPageUrl);
        await stubbedRequest;
      });

      test('detail button click should load details Budget page', async ({ page, jhi }) => {
        await page.locator(entityDetailsButtonSelector).first().click();
        await expect(jhi.entity.getEntityDetailsHeading('budget')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityDetailsBackButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);
      });

      test('edit button click should load edit Budget page and go back', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Budget')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);
      });

      test('edit button click should load edit Budget page and save', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Budget')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateSaveButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);
      });

      test('last delete button click should delete instance of Budget', async ({ page, jhi }) => {
        const deleteRequest = page.waitForResponse(
          response => new URL(response.url()).pathname.startsWith(`${budgetApiUrl}/`) && response.request().method() === 'DELETE',
        );
        const listRequest = entitiesRequest(page);
        await page.locator(entityDeleteButtonSelector).last().click();
        await expect(jhi.entity.getEntityDeleteDialogHeading('budget')).toBeVisible();
        await page.locator(entityConfirmDeleteButtonSelector).click();
        expect((await deleteRequest).status()).toBe(204);
        expect((await listRequest).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);

        budget = undefined;
      });
    });
  });

  test.describe('new Budget page', () => {
    test.beforeEach(async ({ page, jhi }) => {
      await page.goto(budgetPageUrl);
      await page.locator(entityCreateButtonSelector).click();
      await expect(jhi.entity.getEntityCreateUpdateHeading('Budget')).toBeVisible();
    });

    test('should create an instance of Budget', async ({ page }) => {
      await page.locator(`[data-cy="name"]`).fill('solution');
      await expect(page.locator(`[data-cy="name"]`)).toHaveValue('solution');

      await page.locator(`[data-cy="amount"]`).fill('7571.2');
      await expect(page.locator(`[data-cy="amount"]`)).toHaveValue('7571.2');

      await page.locator(`[data-cy="budgetPeriod"]`).fill('during perfectly fra');
      await expect(page.locator(`[data-cy="budgetPeriod"]`)).toHaveValue('during perfectly fra');

      await page.locator(`[data-cy="startDate"]`).fill('2026-12-30');
      await page.locator(`[data-cy="startDate"]`).blur();
      await expect(page.locator(`[data-cy="startDate"]`)).toHaveValue('2026-12-30');

      await page.locator(`[data-cy="endDate"]`).fill('2026-12-29');
      await page.locator(`[data-cy="endDate"]`).blur();
      await expect(page.locator(`[data-cy="endDate"]`)).toHaveValue('2026-12-29');

      await page.locator(`[data-cy="alertThresholdPercent"]`).fill('21');
      await expect(page.locator(`[data-cy="alertThresholdPercent"]`)).toHaveValue('21');

      await expect(page.locator(`[data-cy="notifyEnabled"]`)).not.toBeChecked();
      await page.locator(`[data-cy="notifyEnabled"]`).click();
      await expect(page.locator(`[data-cy="notifyEnabled"]`)).toBeChecked();

      await page.locator(`[data-cy="category"]`).selectOption({ index: 1 });

      const postRequest = page.waitForResponse(
        response => new URL(response.url()).pathname === budgetApiUrl && response.request().method() === 'POST',
      );
      const listRequest = entitiesRequest(page);
      await page.locator(entityCreateSaveButtonSelector).click();

      const postResponse = await postRequest;
      expect(postResponse.status()).toBe(201);
      // Best effort: the body is only needed to delete the instance again in afterEach.
      budget = await postResponse.json().catch(() => undefined);
      expect((await listRequest).status()).toBe(200);
      await expect(page).toHaveURL(url => url.pathname === budgetPageUrl);
    });
  });
});
