import { test, expect } from "@playwright/test";

const PAGE_URL = "http://localhost:3033/test/e2e/index.html";

const emptyDoc = {
  root: { type: "root", version: 1, children: [], direction: "ltr" },
};

const paragraphDoc = {
  root: {
    type: "root",
    version: 1,
    direction: "ltr",
    format: "",
    indent: 0,
    children: [
      {
        type: "paragraph",
        version: 1,
        direction: "ltr",
        format: "",
        indent: 0,
        children: [
          {
            type: "text",
            version: 1,
            text: "Hello from Playwright!",
            format: 0,
            mode: "normal",
            detail: 0,
            style: "",
          },
        ],
        textFormat: 0,
        textStyle: "",
      },
    ],
  },
};

test.beforeEach(async ({ page }) => {
  await page.goto(PAGE_URL);
  await page.waitForFunction(() => window.lexicalPdf !== undefined);
});

test("version returns a non-empty string", async ({ page }) => {
  const v = await page.evaluate(() => window.lexicalPdf.version());
  expect(typeof v).toBe("string");
  expect(v.length).toBeGreaterThan(0);
});

test("generatePdf returns bytes with PDF header", async ({ page }) => {
  const header = await page.evaluate(async (doc) => {
    const bytes = await window.lexicalPdf.generatePdf(doc);
    return new TextDecoder().decode(bytes.slice(0, 5));
  }, paragraphDoc);
  expect(header).toBe("%PDF-");
});

test("generatePdf works with empty document", async ({ page }) => {
  const header = await page.evaluate(async (doc) => {
    const bytes = await window.lexicalPdf.generatePdf(doc);
    return new TextDecoder().decode(bytes.slice(0, 5));
  }, emptyDoc);
  expect(header).toBe("%PDF-");
});

test("Worker API: version + generatePdf + terminate", async ({ page }) => {
  const result = await page.evaluate(async (doc) => {
    const worker = window.lexicalPdf.createPdfWorker();
    const v = await worker.version();
    const bytes = await worker.generatePdf(doc);
    const header = new TextDecoder().decode(bytes.slice(0, 5));
    worker.terminate();
    return { version: v, header, length: bytes.length };
  }, paragraphDoc);

  expect(result.version.length).toBeGreaterThan(0);
  expect(result.header).toBe("%PDF-");
  expect(result.length).toBeGreaterThan(0);
});

test("generatePdf rejects on circular reference", async ({ page }) => {
  const error = await page.evaluate(async () => {
    try {
      // Circular reference can't be JSON-stringified
      const circular: any = { root: {} };
      circular.root.self = circular;
      await window.lexicalPdf.generatePdf(circular);
      return null;
    } catch (e) {
      return (e as Error).message;
    }
  });
  expect(error).toBeTruthy();
});
