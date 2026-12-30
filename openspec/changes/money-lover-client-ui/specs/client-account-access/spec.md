## Purpose

Sign-in, registration, own-profile and password screens, plus the administrator screens for
users and the authorities catalogue.

## ADDED Requirements

### Requirement: Sign-in, session and sign-out

The sign-in screen SHALL exchange username and password with `rememberMe` support through `POST /api/authenticate`, store the returned token, and expose sign-out in the navigation; invalid credentials SHALL show the server's error and a 401 during a session SHALL return to sign-in.

#### Scenario: Remember me extends the session
- **WHEN** the user signs in with "Remember me" checked
- **THEN** the authentication request carries `rememberMe: true` and a token is stored

#### Scenario: Wrong credentials refused
- **WHEN** the user signs in with a wrong password
- **THEN** the server error is shown and the user remains on the sign-in screen

### Requirement: Self-registration

The registration screen SHALL collect login, email, password and confirmation (4–100 chars) and optional `langKey`, submit to `POST /api/register`, and show duplicate-login or invalid-input errors inline; on success the user is guided to sign in.

#### Scenario: New account registers
- **WHEN** a visitor registers a new login and 12-character password
- **THEN** the account is created and the screen shows the account is ready to sign in

#### Scenario: Duplicate login explained
- **WHEN** registration uses an existing login
- **THEN** the server's 400 message is shown on the login field and no account is created

### Requirement: Own profile and password change

The profile screen SHALL show the caller's login (read-only), first name, last name, email, `langKey` and `imageUrl`, save changes through `/api/account`, and show a 400 email conflict inline. The password screen SHALL collect current, new and confirm passwords, call the change-password endpoint, and show a wrong current password as an inline error.

#### Scenario: Profile update saves and language changes
- **WHEN** the user updates first name and `langKey` and saves
- **THEN** a success message is shown and the UI follows the new language

#### Scenario: Login cannot be edited
- **WHEN** the profile screen is open
- **THEN** the login field is read-only and no request can change it

#### Scenario: Wrong current password rejected
- **WHEN** the user submits a wrong current password with a valid new password
- **THEN** the server's 400 message is shown and the password is unchanged

### Requirement: Administrator user management

Administrator screens SHALL list users with pagination and total count (`/api/admin/users`), create and edit users with authority assignment, and delete a user after a confirmation warning that the user's owned records are deleted too. These screens and their navigation SHALL be reachable only for `ROLE_ADMIN`.

#### Scenario: Admin lists and deletes a user
- **WHEN** an admin deletes user `bob` and confirms the cascade warning
- **THEN** `bob` leaves the list and a following sign-in as `bob` is refused

#### Scenario: Non-admin cannot reach admin screens
- **WHEN** a `ROLE_USER`-only user navigates directly to an admin URL
- **THEN** the app shows a not-authorized state and no admin data loads

### Requirement: Authorities catalogue management

The administrator screens SHALL list authorities from `/api/authorities`, allow creating an authority by name (1–50 chars) and deleting one, and let the user editor assign authorities to a user.

#### Scenario: Admin creates and assigns an authority
- **WHEN** an admin creates `ROLE_AUDITOR` and assigns it to a user
- **THEN** the authority appears in the catalogue and the user's saved authorities include it
