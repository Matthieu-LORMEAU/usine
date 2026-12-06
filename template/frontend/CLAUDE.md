# Frontend rules (Angular 22)

Follow the official Angular style guide and CLI defaults. Create files with `npx ng generate`.

- Standalone components, signals, `input()`/`output()`, `inject()`, `@if`/`@for`, zoneless.
- Organize by feature area (src/app/<feature>/), not by type (no components/, services/ folders).
- State: signals in services. No NgRx or other state library unless asked.
- Forms: signal forms (`@angular/forms/signals`); disable submit while `submitting()`.
- UI: Angular Material components (`mat-form-field`, `matButton`, datepicker + timepicker,
  autocomplete, table, dialog...)
  before writing your own or a native input; colors and fonts from the theme (`var(--mat-sys-*)`).
- HTTP: only through the generated client in src/app/api/ (never edit it; `just gen-api`),
  e.g. `inject(Api).invoke(listOrders, { limit: 20 })`.
- Errors from the API are Problem Details. `problemInterceptor` (src/app/errors.ts) shows their
  `detail` for every call; components only catch to stop their own work.
- See src/app/notes/ as the example: a page, its spec, its route. <!-- example: notes -->
- Strict TS + strictTemplates; eslint blocks `any`, `!` and `as` casts (except in tests).
- Accessible by default: semantic HTML, labels on inputs, keyboard usable. angular-eslint's
  accessibility rules and axe (in e2e) check it.
- Fits a phone: the e2e flows also run at phone width; wide content stacks or scrolls, long
  words wrap.
- Look at what you changed: `just e2e` saves each flow's last screen, desktop and phone, in
  e2e/test-results/*/test-finished-1.png. Read those images: tests pass on a page that is cut
  off, overlapping or unstyled. So a flow ends on its page full of data, not after a delete
  (deleting gets a flow of its own).
- No inline `<script>` or third-party scripts: the Content-Security-Policy blocks them.
- Tests: `*.spec.ts` next to the file, testing behavior (what the user sees), not internals.
  Main user flows: Playwright in /e2e. After a click that opens another page, wait for that page
  (its heading) before filling: a field of the same name on the old page takes the text otherwise.
