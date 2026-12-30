## Purpose

Who may call the API: JWT login, role-gated entity endpoints, per-user ownership of records and the audit fields stamped on every write.

## ADDED Requirements

### Requirement: JWT authentication

`POST /api/authenticate` SHALL exchange valid username and password for a signed JWT token; protected endpoints SHALL require `Authorization: Bearer <token>`; a missing, malformed or expired token SHALL receive 401 and invalid credentials SHALL receive 401. Deleting a user SHALL prevent future sign-in; tokens issued before deletion remain valid until their expiry (no revocation list).

#### Scenario: Valid login returns a usable token
- **WHEN** a registered user posts correct credentials to `/api/authenticate`
- **THEN** a token is returned and a subsequent request carrying it on a protected route succeeds

#### Scenario: Missing token refused
- **WHEN** a protected route is called with no Authorization header
- **THEN** the server responds 401

#### Scenario: Wrong password refused
- **WHEN** a login is attempted with a wrong password
- **THEN** the server responds 401 and no token is issued

### Requirement: Role-gated entity endpoints

Entity endpoints under `/api` SHALL require `ROLE_USER`; user administration endpoints under `/api/admin/users` SHALL require `ROLE_ADMIN`; writes to `/api/currencies` (`POST`, `PUT`, `DELETE`) SHALL require `ROLE_ADMIN`; an authenticated caller lacking the required role SHALL receive 403.

#### Scenario: User without admin role blocked from admin routes
- **WHEN** a caller holding only `ROLE_USER` calls `/api/admin/users`
- **THEN** the server responds 403

#### Scenario: User without admin role cannot edit currencies
- **WHEN** a caller holding only `ROLE_USER` creates, updates or deletes a currency
- **THEN** the server responds 403

### Requirement: Per-user ownership isolation

Every entity carrying an owner SHALL be stamped with the authenticated caller as owner on create; list, read, update and delete SHALL only act on rows owned by the caller, and a row owned by another user SHALL be indistinguishable from a missing row (404).

#### Scenario: Lists show only own rows
- **WHEN** user B lists transactions while user A owns one
- **THEN** user B's listing does not contain user A's transaction

#### Scenario: Cross-user read returns 404
- **WHEN** user B requests the id of a transaction owned by user A
- **THEN** the server responds 404

#### Scenario: Owner is taken from the token
- **WHEN** a transaction is created with an `owner` in the body pointing at another user
- **THEN** the stored owner is the authenticated caller, not the body value

### Requirement: Audit fields

`createdBy`, `createdDate`, `lastModifiedBy` and `lastModifiedDate` SHALL be set by the service layer on create and update and SHALL NOT be accepted from the request body; clients SHALL be able to read them on returned records.

#### Scenario: Create stamps audit fields
- **WHEN** a wallet is created by user `alice`
- **THEN** the stored record has `createdBy` `alice` and a non-null `createdDate`

#### Scenario: Update moves only modification fields
- **WHEN** user `bob` updates the wallet
- **THEN** `createdBy`/`createdDate` are unchanged while `lastModifiedBy` is `bob` and `lastModifiedDate` is refreshed

#### Scenario: Client-supplied audit values ignored
- **WHEN** a create request body includes `createdBy` set to another user
- **THEN** the stored `createdBy` is the authenticated caller
