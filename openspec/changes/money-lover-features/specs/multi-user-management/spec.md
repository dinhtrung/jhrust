## Purpose

Multiple user accounts: self-registration, sign-in session lifetime, own-profile management, password change, administrator user management and authorities — layered on top of `user-access-control`, which owns the token, roles, ownership and audit rules.

## ADDED Requirements

### Requirement: Self-registration

`POST /api/register` SHALL accept `login`, `email` (both lower-cased on store), `password` (4–100 chars) and an optional `langKey`; it SHALL reject a duplicate login or duplicate email with 400, return 201 on success, and create an already-activated account holding `ROLE_USER` with no email verification (email is disabled in `.yo-rc.json`).

#### Scenario: New account registers and signs in
- **WHEN** a new login, unused email and a 12-character password are posted to `/api/register`
- **THEN** the server returns 201 and the same credentials authenticate successfully with role `ROLE_USER`

#### Scenario: Duplicate login rejected
- **WHEN** registration uses a login already present in `users`
- **THEN** the server returns 400 naming the login and no account is created

#### Scenario: Password outside length bounds rejected
- **WHEN** registration uses a 3-character password or a password over 100 characters
- **THEN** the server returns 400 and no account is created

### Requirement: Remember-me session lifetime

`POST /api/authenticate` SHALL honour a `rememberMe` flag in the request body: true SHALL issue a token with the longer lifetime, false or absent SHALL issue the standard-lifetime token; the token SHALL be returned both in an `Authorization` response header carrying the scheme `Bearer` plus the token and in the body as `idToken`.

#### Scenario: Remember me extends the token lifetime
- **WHEN** the same account signs in with `rememberMe` true and with `rememberMe` false
- **THEN** the token issued for `rememberMe` true has a later expiry than the other one

#### Scenario: Token returned in header and body
- **WHEN** a valid login is submitted
- **THEN** the response carries an `Authorization` header whose value is the scheme `Bearer` followed by the token, and the same token under `idToken` in the body

### Requirement: Own profile read and update

`GET /api/account` SHALL return the authenticated caller's own profile (`id`, `login`, `firstName`, `lastName`, `email`, `activated`, `langKey`, `imageUrl`, `authorities`); `POST /api/account` SHALL update `firstName`, `lastName`, `email`, `langKey` and `imageUrl`, SHALL keep `login` immutable, and SHALL reject an email already used by another account with 400.

#### Scenario: Profile update returns the new values
- **WHEN** the caller posts a new `firstName` and `lastName` to `/api/account`
- **THEN** a following `GET /api/account` returns those values

#### Scenario: Login cannot be changed
- **WHEN** the caller tries to change `login` through `/api/account`
- **THEN** the stored login is unchanged

#### Scenario: Email taken by another account rejected
- **WHEN** the caller posts an email belonging to a different account
- **THEN** the server returns 400 and the email is unchanged

### Requirement: Password change

`POST /api/account/change-password` SHALL require the caller's `currentPassword` to verify and a new password of 4–100 characters; a wrong current password or an out-of-range new password SHALL return 400; after success the new password SHALL authenticate and the old one SHALL fail.

#### Scenario: Correct current password changes the credential
- **WHEN** the caller posts the correct current password and a valid new password
- **THEN** sign-in with the new password succeeds and sign-in with the old password returns 401

#### Scenario: Wrong current password rejected
- **WHEN** the caller posts a wrong current password
- **THEN** the server returns 400 and the password is unchanged

### Requirement: Administrator user management

`/api/admin/users` SHALL list users with pagination and `X-Total-Count`, create a user, update a user and read or delete a user by login; every operation SHALL require `ROLE_ADMIN` (403 otherwise); deleting a user SHALL make that login fail to authenticate thereafter.

#### Scenario: Admin lists users with total header
- **WHEN** an admin requests `/api/admin/users` page 0 size 20
- **THEN** the paged user list is returned with `X-Total-Count`

#### Scenario: Admin deletes a user
- **WHEN** an admin deletes the user with login `bob`
- **THEN** a subsequent sign-in as `bob` returns 401

#### Scenario: Non-admin refused
- **WHEN** a caller holding only `ROLE_USER` calls `/api/admin/users`
- **THEN** the server returns 403

### Requirement: Authorities catalogue

`/api/authorities` SHALL let an administrator list, create (by name, 1–50 chars), read and delete authorities; the catalogue SHALL start with `ROLE_USER` and `ROLE_ADMIN`; a user's `authorities` list SHALL be assignable by the administrator when creating or updating that user.

#### Scenario: Admin creates an authority
- **WHEN** an admin posts the name `ROLE_AUDITOR` to `/api/authorities`
- **THEN** the authority is returned by a following listing

#### Scenario: Admin assigns an authority to a user
- **WHEN** an admin updates a user with `authorities` containing `ROLE_ADMIN`
- **THEN** that user's next sign-in yields an admin-capable account

### Requirement: User directory exposes no credentials

`GET /api/users` SHALL return a paginated directory of users for authenticated callers with `X-Total-Count`; each entry SHALL include identity and profile fields (`id`, `login`, `firstName`, `lastName`, `email`, `activated`, `langKey`, `imageUrl`, `authorities`) and SHALL NEVER include a password hash or credential.

#### Scenario: Directory rows carry no password hash
- **WHEN** an authenticated caller lists `/api/users`
- **THEN** no returned field contains a password hash or credential value

#### Scenario: Directory is paginated
- **WHEN** more than 20 users exist and page 0 size 20 is requested
- **THEN** 20 rows are returned and `X-Total-Count` is the full user count

### Requirement: Deleting a user removes owned records

Deleting a user SHALL also delete every Wallet, Category, Event, Transaction, Budget and RecurringTransaction owned by that user, leaving other users' records untouched. A deleted login SHALL fail future authentication; tokens issued before deletion remain valid until their expiry.

#### Scenario: Owned records cascade with the user
- **WHEN** an admin deletes user `bob` who owns one wallet and two transactions
- **THEN** the wallet and both transactions are gone

#### Scenario: Other users' records survive
- **WHEN** user `alice` owns a wallet and `bob` is deleted
- **THEN** `alice`'s wallet is unchanged
