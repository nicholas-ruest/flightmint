import { expect, test, type Page, type TestInfo } from "@playwright/test";

type Faults = {
  console: string[];
  page: string[];
  requests: string[];
  responses: string[];
};

function captureFaults(page: Page): Faults {
  const faults: Faults = { console: [], page: [], requests: [], responses: [] };
  page.on("console", (message) => {
    if (message.type() === "error") faults.console.push(message.text());
  });
  page.on("pageerror", (error) => faults.page.push(error.message));
  page.on("requestfailed", (request) => {
    faults.requests.push(`${request.method()} ${request.url()} ${request.failure()?.errorText ?? ""}`);
  });
  page.on("response", (response) => {
    if (response.status() >= 400) faults.responses.push(`${response.status()} ${response.url()}`);
  });
  return faults;
}

let faults: Faults;

test.beforeEach(async ({ page }) => {
  faults = captureFaults(page);
  await page.goto("/");
});

test.afterEach(async ({ page }, testInfo: TestInfo) => {
  void page;
  expect(faults, `browser faults in ${testInfo.title}`).toEqual({
    console: [],
    page: [],
    requests: [],
    responses: [],
  });
});

test("mints and records a Rust-owned rehearsal finding", async ({ page }) => {
  await page.getByRole("button", { name: "Load example flight" }).click();
  await expect(page.getByText("agent-checkout-42")).toBeVisible();
  await expect(page.getByText("READY TO REHEARSE")).toBeVisible();

  const receiptBefore = await page.locator("#receipt").textContent();
  const first = page.locator(".rehearse").first();
  await first.click();
  await expect(first).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#receipt")).not.toHaveText(receiptBefore ?? "");

  const downloadPromise = page.waitForEvent("download");
  await page.locator("#download").click();
  const download = await downloadPromise;
  const stream = await download.createReadStream();
  let exported = "";
  for await (const chunk of stream) exported += chunk.toString();
  expect(exported).toContain("rehearsal_findings");
});

test("hostile import preserves accepted flight", async ({ page }) => {
  await page.getByRole("button", { name: "Load example flight" }).click();
  const receipt = await page.locator("#receipt").textContent();
  await page.getByRole("button", { name: "Try hostile import" }).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(page.locator("#receipt")).toHaveText(receipt ?? "");
});

test("tampered restored state is rejected by Rust", async ({ page }) => {
  await page.getByRole("button", { name: "Load example flight" }).click();
  await page.evaluate(() => {
    const key = "flightmint:last-accepted";
    const stored = JSON.parse(localStorage.getItem(key) ?? "{}") as {
      receipt?: string;
      pack?: string;
    };
    stored.receipt = "0".repeat(64);
    stored.pack = '{"schema":"flightmint.flight-pack/v1","forged":true}';
    localStorage.setItem(key, JSON.stringify(stored));
  });
  await page.reload();
  await expect(page.getByText("Your decision runway appears here")).toBeVisible();
  await expect(page.locator("#ready")).toBeHidden();
  expect(await page.evaluate(() => localStorage.getItem("flightmint:last-accepted"))).toBeNull();
});

test("keyboard, focus, reduced motion, and responsive overflow stay usable", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "FlightMint home" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Load example flight" })).toBeFocused();
  const animationName = await page.locator(".orbit i").first().evaluate((element) =>
    getComputedStyle(element).animationName,
  );
  expect(animationName).toBe("none");
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow).toBeLessThanOrEqual(0);
});
