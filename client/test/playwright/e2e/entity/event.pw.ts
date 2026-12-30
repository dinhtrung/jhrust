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

const eventPageUrl = '/event';
const eventSample = { name: 'almost questionable recompense' };

const eventApiUrl = '/api/events';

const entitiesRequest = (page: import('@playwright/test').Page) =>
  page.waitForResponse(response => new URL(response.url()).pathname === eventApiUrl && response.request().method() === 'GET');

test.describe('Event e2e test', () => {
  let event;

  test.beforeEach(async ({ jhi }) => {
    const { username, password } = jhi.credentials();
    await jhi.login(username, password);
  });

  test.afterEach(async ({ jhi }) => {
    if (event) {
      await jhi.authenticatedRequest({
        method: 'DELETE',
        url: `/api/events/${event.id}`,
      });
      event = undefined;
    }
  });

  test('Events menu should load Events page', async ({ page, jhi }) => {
    const response = entitiesRequest(page);
    await page.goto('/');
    await jhi.navbar.clickOnEntityMenuItem('event');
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
    await expect(jhi.entity.getEntityHeading('Event')).toBeVisible();
    await expect(page).toHaveURL(url => url.pathname === eventPageUrl);
  });

  test.describe('Event page', () => {
    test('should have translated page title', async ({ page, jhi }) => {
      await page.goto(eventPageUrl);
      await expect(jhi.entity.getEntityHeading('Event')).not.toContainText('jhrustApp.event.home.title');
    });

    test.describe('create button click', () => {
      test.beforeEach(async ({ page }) => {
        const response = entitiesRequest(page);
        await page.goto(eventPageUrl);
        await response;
      });

      test('should load create Event page', async ({ page, jhi }) => {
        await page.locator(entityCreateButtonSelector).click();
        await expect(page).toHaveURL(url => url.pathname === `${eventPageUrl}/new`);
        await expect(jhi.entity.getEntityCreateUpdateHeading('Event')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === eventPageUrl);
      });
    });

    test.describe('with existing value', () => {
      test.beforeEach(async ({ page, jhi }) => {
        event = await (
          await jhi.authenticatedRequest({
            method: 'POST',
            url: '/api/events',
            body: eventSample,
          })
        ).json();

        await page.route(
          url => url.pathname === eventApiUrl,
          route =>
            route.fulfill({
              status: 200,
              headers: {
                link: '<http://localhost/api/events?page=0&size=20>; rel="last",<http://localhost/api/events?page=0&size=20>; rel="first"',
              },
              json: [event],
            }),
          { times: 1 },
        );

        // Cypress waited on the stubbed request (cy.wait('@entitiesRequestInternal')); without it the test
        // can act before the row is rendered.
        const stubbedRequest = entitiesRequest(page);
        await page.goto(eventPageUrl);
        await stubbedRequest;
      });

      test('detail button click should load details Event page', async ({ page, jhi }) => {
        await page.locator(entityDetailsButtonSelector).first().click();
        await expect(jhi.entity.getEntityDetailsHeading('event')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityDetailsBackButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === eventPageUrl);
      });

      test('edit button click should load edit Event page and go back', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Event')).toBeVisible();
        await expect(page.locator(entityCreateSaveButtonSelector)).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateCancelButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === eventPageUrl);
      });

      test('edit button click should load edit Event page and save', async ({ page, jhi }) => {
        await page.locator(entityEditButtonSelector).first().click();
        await expect(jhi.entity.getEntityCreateUpdateHeading('Event')).toBeVisible();
        const response = entitiesRequest(page);
        await page.locator(entityCreateSaveButtonSelector).click();
        expect((await response).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === eventPageUrl);
      });

      test('last delete button click should delete instance of Event', async ({ page, jhi }) => {
        const deleteRequest = page.waitForResponse(
          response => new URL(response.url()).pathname.startsWith(`${eventApiUrl}/`) && response.request().method() === 'DELETE',
        );
        const listRequest = entitiesRequest(page);
        await page.locator(entityDeleteButtonSelector).last().click();
        await expect(jhi.entity.getEntityDeleteDialogHeading('event')).toBeVisible();
        await page.locator(entityConfirmDeleteButtonSelector).click();
        expect((await deleteRequest).status()).toBe(204);
        expect((await listRequest).status()).toBe(200);
        await expect(page).toHaveURL(url => url.pathname === eventPageUrl);

        event = undefined;
      });
    });
  });

  test.describe('new Event page', () => {
    test.beforeEach(async ({ page, jhi }) => {
      await page.goto(eventPageUrl);
      await page.locator(entityCreateButtonSelector).click();
      await expect(jhi.entity.getEntityCreateUpdateHeading('Event')).toBeVisible();
    });

    test('should create an instance of Event', async ({ page }) => {
      await page.locator(`[data-cy="name"]`).fill('plastic soliloquy now');
      await expect(page.locator(`[data-cy="name"]`)).toHaveValue('plastic soliloquy now');

      await page.locator(`[data-cy="startDate"]`).fill('2026-12-30');
      await page.locator(`[data-cy="startDate"]`).blur();
      await expect(page.locator(`[data-cy="startDate"]`)).toHaveValue('2026-12-30');

      await page.locator(`[data-cy="endDate"]`).fill('2026-12-30');
      await page.locator(`[data-cy="endDate"]`).blur();
      await expect(page.locator(`[data-cy="endDate"]`)).toHaveValue('2026-12-30');

      await page.locator(`[data-cy="note"]`).fill('../fake-data/blob/hipster.txt');
      await expect(page.locator(`[data-cy="note"]`)).toHaveValue(new RegExp('../fake-data/blob/hipster.txt'));

      const postRequest = page.waitForResponse(
        response => new URL(response.url()).pathname === eventApiUrl && response.request().method() === 'POST',
      );
      const listRequest = entitiesRequest(page);
      await page.locator(entityCreateSaveButtonSelector).click();

      const postResponse = await postRequest;
      expect(postResponse.status()).toBe(201);
      // Best effort: the body is only needed to delete the instance again in afterEach.
      event = await postResponse.json().catch(() => undefined);
      expect((await listRequest).status()).toBe(200);
      await expect(page).toHaveURL(url => url.pathname === eventPageUrl);
    });
  });
});
