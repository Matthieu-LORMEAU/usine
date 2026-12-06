import { defineConfig, devices } from "@playwright/test";

// BASE_URL set (CI, `just e2e-stack`): test the production-like Docker stack.
// Not set (devcontainer, `just e2e`): start the backend and `ng serve` here.
const baseURL = process.env["BASE_URL"] ?? "http://localhost:4200";

export default defineConfig({
  testDir: "./tests",
  forbidOnly: !!process.env["CI"],
  retries: process.env["CI"] ? 1 : 0,
  use: {
    baseURL,
    trace: "retain-on-failure",
    // test-results/*/test-finished-1.png: what each flow looks like, for whoever changed it to see.
    screenshot: "on",
    // http://frontend:8080 isn't a secure origin, so Chrome would ignore the headers that need one
    // (COOP); production serves HTTPS, so test as a secure origin too.
    launchOptions: { args: [`--unsafely-treat-insecure-origin-as-secure=${baseURL}`] },
  },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"] } },
    { name: "phone", use: { ...devices["Pixel 7"] } },
  ],
  webServer: process.env["BASE_URL"]
    ? undefined
    : [
        {
          command: "cargo run -p api --bin api",
          cwd: "../backend",
          url: "http://localhost:8080/api/health",
          timeout: 300_000,
          reuseExistingServer: true,
        },
        {
          command: "npx ng serve --port 4200",
          cwd: "../frontend",
          url: "http://localhost:4200",
          timeout: 180_000,
          reuseExistingServer: true,
        },
      ],
});
