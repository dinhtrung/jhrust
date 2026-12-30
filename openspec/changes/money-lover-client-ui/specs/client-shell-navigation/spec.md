## Purpose

The signed-in Money Lover workspace shell: navigation, locale and formatting conventions,
responsive layout, global feedback states, light/dark themes and the accessibility baseline.

## ADDED Requirements

### Requirement: Authenticated workspace shell

After sign-in the app SHALL land on the dashboard at `/` with persistent navigation to Dashboard, Transactions, Wallets, Categories, Budgets, Events, Recurring, Import/Export and Account; admin links appear only for `ROLE_ADMIN`; anonymous visitors get sign-in or registration, never app data.

#### Scenario: Signed-in user lands on the dashboard
- **WHEN** a signed-in user opens `/`
- **THEN** the monthly dashboard loads and the navigation lists every domain screen

#### Scenario: Admin navigation is role-gated
- **WHEN** a user holding only `ROLE_USER` signs in
- **THEN** no admin navigation item is rendered
- **WHEN** a user holding `ROLE_ADMIN` signs in
- **THEN** the admin section link is rendered

#### Scenario: Anonymous visitor is redirected
- **WHEN** an anonymous visitor opens `/transactions`
- **THEN** the sign-in screen is shown and no ledger data is rendered

### Requirement: Vietnamese and English locales

Every user-facing string SHALL come from the i18n catalogues with complete English and Vietnamese translations; the account `langKey` SHALL select the locale, and changing it in the profile SHALL switch the UI language. New components SHALL NOT hardcode display strings.

#### Scenario: Profile language switches the UI
- **WHEN** a user changes `langKey` from `en` to `vi` in the profile and saves
- **THEN** navigation, headings and buttons render in Vietnamese

#### Scenario: Catalogue keys stay in parity
- **WHEN** the `en` and `vi` catalogues are compared
- **THEN** every key used by the UI exists in both with non-empty text

### Requirement: Money and date display conventions

Money SHALL render in its currency with locale-aware grouping and the currency's `decimalPlaces` (VND shows no decimals); reports and aggregates render in the base reporting currency labelled with its code. Dates render in `Asia/Ho_Chi_Minh` as `DD/MM/YYYY`; report periods use `YYYY-MM`. Income and expense SHALL be distinguishable by sign and text label, never colour alone.

#### Scenario: VND amount formatting
- **WHEN** an amount of 1500000 VND is displayed
- **THEN** it renders with thousands separators and no decimal digits

#### Scenario: Income and expense are readable without colour
- **WHEN** an income of 200000 and an expense of −50000 are listed
- **THEN** each carries a sign and a text label in addition to colour

#### Scenario: Local date from a UTC instant
- **WHEN** a transaction dated 2026-12-31T17:30:00Z is displayed
- **THEN** its date renders as 01/01/2027

### Requirement: Responsive layout

Every screen SHALL be usable from 360px to 1440px and wider without horizontal page scroll; navigation collapses to a drawer or sheet on small screens; tables become stacked cards or scroll within their container, and primary actions remain reachable.

#### Scenario: Phone width layout
- **WHEN** a primary screen is viewed at 360px width
- **THEN** no horizontal page scroll occurs and the primary action is reachable

#### Scenario: Desktop width layout
- **WHEN** the same screen is viewed at 1440px width
- **THEN** content uses the wider layout without stretched unreadable lines

### Requirement: Global loading, empty and error states

Every data screen SHALL show a loading state while fetching, a purposeful empty state naming the next action, and an error state with retry. Failed mutations SHALL show the server's message; a 401 SHALL return the user to sign-in.

#### Scenario: Empty list offers the next action
- **WHEN** a new account opens Transactions with no records
- **THEN** an empty state explains the ledger is empty and offers to add a transaction

#### Scenario: Server error message is shown
- **WHEN** a save request fails with a 400 or 409 response
- **THEN** the response message is visible on the screen and the form keeps the entered values

#### Scenario: Expired session returns to sign-in
- **WHEN** any API call responds 401
- **THEN** the session is cleared and the sign-in screen is shown

### Requirement: Light and dark themes

The app SHALL offer light and dark themes, starting from the OS `prefers-color-scheme` and persisting an explicit user choice in the browser; both themes SHALL meet the design-quality contrast gate.

#### Scenario: OS dark preference selects dark
- **WHEN** the browser reports dark mode and the user has no saved choice
- **THEN** the app starts in the dark theme

#### Scenario: Explicit theme choice persists
- **WHEN** the user switches theme and reloads the app
- **THEN** the chosen theme is restored

### Requirement: Accessibility baseline

Interactive elements SHALL be keyboard reachable with visible focus and accessible names; pages SHALL use landmarks and ordered headings; form errors SHALL be associated with their inputs; motion SHALL respect `prefers-reduced-motion`.

#### Scenario: Keyboard-only transaction entry
- **WHEN** a keyboard-only user opens the transaction form
- **THEN** every field, the submit action and the cancel action are reachable in order with visible focus

#### Scenario: Invalid field announces its error
- **WHEN** a required form field is submitted empty
- **THEN** the field is marked invalid and its error text is associated with the input

### Requirement: Product identity replaces JHipster boilerplate

The generated JHipster demo content and promotional links SHALL be removed from the user experience; sign-in, registration and the shell SHALL present the product identity defined in `PRODUCT.md` and `DESIGN.md`.

#### Scenario: Home page carries no generator content
- **WHEN** any page in the app is inspected
- **THEN** no "Welcome, Java Hipster" text or JHipster promotional link is present
