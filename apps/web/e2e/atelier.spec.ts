import { expect, test, type Page } from "@playwright/test";
import { statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const fixtures = path.join(path.dirname(fileURLToPath(import.meta.url)), "fixtures");

async function openApp(page: Page) {
  await page.goto("/");
  await expect(page.locator(".status-item").first()).toContainText("Moteur local connecté");
  await expect(page.locator(".status-engine")).toHaveText("Moteur classique (bitmap v3)");
}

async function openSettings(page: Page) {
  await page
    .locator(".sidebar")
    .getByRole("button", { name: "Ouvrir les paramètres" })
    .click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("radio")).toHaveCount(2);
  return dialog;
}

/**
 * Observe le FormData réellement envoyé par le navigateur. Playwright ne
 * restitue pas le corps multipart d'une requête fetch ; ce témoin vérifie que
 * le moteur choisi dans la fenêtre de paramétrage part bien avec /api/generate.
 */
async function instrumentGenerate(page: Page) {
  await page.evaluate(() => {
    const instrumented = window as Window & { __sentDigitizer?: string | null };
    if (instrumented.__sentDigitizer !== undefined) return;
    const originalFetch = window.fetch.bind(window);
    window.fetch = (input: RequestInfo | URL, init?: RequestInit) => {
      if (
        typeof input === "string" &&
        input.includes("/api/generate") &&
        init?.body instanceof FormData
      ) {
        const value = init.body.get("digitizer");
        instrumented.__sentDigitizer = typeof value === "string" ? value : null;
      }
      return originalFetch(input, init);
    };
  });
}

async function sentDigitizer(page: Page): Promise<string | null> {
  return page.evaluate(() => {
    const instrumented = window as Window & { __sentDigitizer?: string | null };
    return instrumented.__sentDigitizer ?? null;
  });
}

test("charge l'atelier et expose le moteur classique par défaut", async ({ page }) => {
  await openApp(page);

  const dialog = await openSettings(page);
  await expect(dialog.getByRole("radio", { name: /Moteur classique/ })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect(dialog.getByRole("radio", { name: /Moteur H/ })).toHaveAttribute(
    "aria-checked",
    "false",
  );
  await expect(dialog.getByText("Moteur H")).toBeVisible();

  await dialog.getByRole("button", { name: "Fermer", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByRole("heading", { name: "Digitaliser" })).toBeVisible();
});

test("change de moteur, persiste le choix et génère un PNG avec le moteur H", async ({ page }) => {
  await openApp(page);

  const dialog = await openSettings(page);
  await dialog.getByRole("radio", { name: /Moteur H/ }).click();
  await expect(dialog.getByRole("radio", { name: /Moteur H/ })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect
    .poll(() => page.evaluate(() => localStorage.getItem("broderie.engine")))
    .toBe("moteur-h");
  await dialog.getByRole("button", { name: "Fermer", exact: true }).click();

  await page.reload();
  await expect(page.locator(".status-engine")).toHaveText("Moteur H");
  await instrumentGenerate(page);

  await page.locator('input[type="file"]').setInputFiles(path.join(fixtures, "logo.png"));
  await expect(page.locator(".filename")).toHaveText("logo.png");
  await expect(page.getByText("Moteur actif :")).toContainText("Moteur H");

  const responsePromise = page.waitForResponse(
    (response) => response.request().method() === "POST" && response.url().includes("/api/generate"),
  );

  await page.getByRole("button", { name: "Générer le motif" }).click();

  const response = await responsePromise;
  expect(response.status()).toBe(200);
  expect(await sentDigitizer(page)).toBe("moteur-h");
  await expect(page.getByText(/Motif généré : \d+ points/)).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".assignment li").first()).toBeVisible();
  await expect(page.locator(".status-engine")).toHaveText("Moteur H");
});

test("génère un SVG, contrôle la qualité et télécharge le DST", async ({ page }) => {
  await openApp(page);

  await instrumentGenerate(page);
  await page.locator('input[type="file"]').setInputFiles(path.join(fixtures, "logo.svg"));
  await expect(page.locator(".filename")).toHaveText("logo.svg");

  const responsePromise = page.waitForResponse(
    (response) => response.request().method() === "POST" && response.url().includes("/api/generate"),
  );
  await page.getByRole("button", { name: "Générer le motif" }).click();
  expect((await responsePromise).status()).toBe(200);
  expect(await sentDigitizer(page)).toBe("classique");

  await expect(page.getByText(/Motif généré : \d+ points/)).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".toolbar-metrics")).toContainText("points");

  const rail = page.getByRole("complementary", { name: "Contexte de broderie" });
  await page.getByRole("tab", { name: /Contrôler/ }).click();
  await expect(
    rail.getByRole("heading", { name: "Qualité", exact: true }),
  ).toBeVisible();
  await expect(page.locator(".rule")).toHaveCount(11);

  await page.getByRole("tab", { name: /Exporter/ }).click();
  await expect(rail.locator("h2", { hasText: /^Export$/ })).toBeVisible();
  const downloadButton = rail.getByRole("button", { name: /Télécharger le DST/ });
  await expect(downloadButton).toBeEnabled();

  const [download] = await Promise.all([
    page.waitForEvent("download"),
    downloadButton.click(),
  ]);
  expect(download.suggestedFilename()).toMatch(/\.dst$/i);
  const saved = await download.path();
  expect(saved).toBeTruthy();
  expect(statSync(saved as string).size).toBeGreaterThan(512);
  await expect(page.getByText(/DST téléchargé :/)).toBeVisible();
});
