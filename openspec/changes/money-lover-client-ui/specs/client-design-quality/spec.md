## Purpose

The Impeccable (https://impeccable.style) design workflow and the quality gates that make
the client UI distinctive, coherent, accessible and free of template and AI-default slop.

## ADDED Requirements

### Requirement: Impeccable installed in the project

The repository SHALL install Impeccable at project scope for the coding tools used in this rig (`npx impeccable install --providers=claude,codex --scope=project`) and commit the installed skill, its configuration and shared artifacts per Impeccable's documentation; `npx impeccable doctor` SHALL report a working setup.

#### Scenario: Skill is present for both harnesses
- **WHEN** a fresh checkout is inspected
- **THEN** the Impeccable skill is present for Claude Code and Codex and the committed `.impeccable/config.json` exists

#### Scenario: Setup is healthy
- **WHEN** `npx impeccable doctor` runs
- **THEN** it reports no broken hooks or missing context

### Requirement: Product and design context exist before screens

`PRODUCT.md` (from `/impeccable init`) and `DESIGN.md` (from `/impeccable document`) SHALL be committed before bulk screen work. `DESIGN.md` SHALL record the visual direction, colour, typography, spacing, radius, elevation and motion tokens, component patterns and theme rules that every screen follows.

#### Scenario: Context files are in the repository
- **WHEN** the UI work starts
- **THEN** `PRODUCT.md` and `DESIGN.md` exist at the repository root and describe this product

#### Scenario: Screens use the documented system
- **WHEN** a screen is reviewed
- **THEN** its components and tokens trace to `DESIGN.md` and unexplained one-off styles are absent

### Requirement: Distinctive visual direction chosen through shape

The redesign SHALL replace the generated JHipster/Bootswatch default look with a distinctive direction chosen through `/impeccable shape` and approved by the owner; the direction SHALL fit a personal-finance app and apply coherently to every screen, with no mixed component styles or unexplained detector findings.

#### Scenario: Owner approves direction before bulk screens
- **WHEN** screen work begins
- **THEN** a recorded shape decision names the chosen direction and the owner approved it

#### Scenario: No generator default look remains
- **WHEN** the redesigned screens are inspected
- **THEN** the default Bootswatch theme and generator card/table styling are replaced by the documented design system

### Requirement: Impeccable detector passes

`npx impeccable detect` on the client source SHALL report zero findings, and on the rendered dev server (`http://localhost:9000`) SHALL report zero contrast or tiny-text findings; any waived finding SHALL carry an explicit ignored rule with a written reason recorded in `DESIGN.md`.

#### Scenario: Source scan is clean
- **WHEN** the client source is scanned with the detector
- **THEN** the scan reports no findings

#### Scenario: Rendered page scan is clean
- **WHEN** the primary screens are scanned on the running dev server
- **THEN** no contrast or tiny-text findings are reported

#### Scenario: Every waiver is explained
- **WHEN** a finding is waived with an ignore
- **THEN** the rule and reason are listed in `DESIGN.md`

### Requirement: Critique and audit gates per screen

Before a UI slice is declared done, `/impeccable critique` SHALL be run on each primary screen with no unresolved P0 or P1 findings, and `/impeccable audit` SHALL report no P0 or P1 findings; the reports SHALL be attached as slice evidence.

#### Scenario: Critique gate
- **WHEN** a slice's primary screens are critiqued
- **THEN** the critique reports are attached and no P0/P1 finding is left open

#### Scenario: Audit gate
- **WHEN** an accessibility, theming, responsive and performance audit runs
- **THEN** no P0 or P1 finding remains open

### Requirement: Finish passes and repeatable check script

Each finished slice SHALL run `/impeccable polish` and `/impeccable harden` over its screens, and the client `package.json` SHALL expose a script that runs the detector over the client source and exits non-zero on findings so the check repeats outside an agent session.

#### Scenario: Finish passes recorded
- **WHEN** a slice is closed
- **THEN** its notes record the polish and harden passes and the resulting fixes

#### Scenario: Detector script is repeatable
- **WHEN** the detector npm script runs on the client
- **THEN** it exits zero on a clean source tree and non-zero when a finding is present

### Requirement: Visual evidence for each slice

Every UI slice SHALL attach screenshots of its primary screens in light and dark themes at desktop and mobile widths, taken from the running app, together with the detector, critique and audit results.

#### Scenario: Slice evidence bundle
- **WHEN** a slice is handed to QA and review
- **THEN** its evidence contains desktop and mobile screenshots in both themes plus the gate reports
