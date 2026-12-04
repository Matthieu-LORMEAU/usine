import { defineConfig, devices } from "@playwright/test";

// BASE_URL set (CI, `just e2e-stack`): test the production-like Docker stack.
// Not set (devcontainer, `just e2e`): start the backend and `ng serve` here.
const baseURL = process.env["BASE_URL"] ?? "http://localhost:4200";

export default defineConfig({
  testDir: "./tests",
  forbidOnly: !!process.env["CI"],
  retries: process.env["CI"] ? 1 : 0,
  use: { baseURL, trace: "retain-on-failure" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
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
