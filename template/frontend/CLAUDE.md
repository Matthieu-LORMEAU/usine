# Frontend rules (Angular 22)

Follow the official Angular style guide and CLI defaults. Create files with `npx ng generate`.

- Standalone components, signals, `input()`/`output()`, `inject()`, `@if`/`@for`, zoneless.
- Organize by feature area (src/app/<feature>/), not by type (no components/, services/ folders).
- State: signals in services. No NgRx or other state library unless asked.
- HTTP: only through the generated client in src/app/api/ (never edit it; `just gen-api`).
  Sign-in is a session cookie; HttpClient adds the CSRF header itself. Google sign-in is a plain
  link to `/api/auth/google/start`; failures come back as `/?login_error=google`.
- Errors from the API are Problem Details: show `detail` to the user, one shared handler.
- Strict TS + strictTemplates; eslint blocks `any`, `!` and `as` casts (except in tests).
- Accessible by default: semantic HTML, labels on inputs, keyboard usable. angular-eslint's
  accessibility rules and axe (in e2e) check it.
- No inline `<script>` or third-party scripts: the Content-Security-Policy blocks them.
- Tests: `*.spec.ts` next to the file, testing behavior (what the user sees), not internals.
  Main user flows: Playwright in /e2e.
