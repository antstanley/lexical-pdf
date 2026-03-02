import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it, beforeAll } from "vitest";

const __dirname = dirname(fileURLToPath(import.meta.url));
const wasmDir = join(__dirname, "..", "..", "wasm");

let wasm: {
  default: (bytes: BufferSource) => Promise<unknown>;
  version: () => string;
  generate_pdf: (json: string) => Uint8Array;
  default_config: () => unknown;
};

beforeAll(async () => {
  wasm = await import(join(wasmDir, "lexical_pdf.js"));
  const wasmBytes = await readFile(join(wasmDir, "lexical_pdf_bg.wasm"));
  await wasm.default(wasmBytes);
});

describe("version", () => {
  it("returns a semver-like string", () => {
    const v = wasm.version();
    expect(v).toMatch(/^\d+\.\d+\.\d+/);
  });
});

describe("default_config", () => {
  it("returns an object with expected keys", () => {
    const config = wasm.default_config() as Record<string, unknown>;
    expect(config).toBeTypeOf("object");
    expect(config).toHaveProperty("page");
  });
});

describe("generate_pdf", () => {
  const emptyDoc = {
    doc: {
      root: { type: "root", version: 1, children: [], direction: "ltr" },
    },
  };

  const docWithParagraph = {
    doc: {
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
                text: "Hello from vitest!",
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
    },
  };

  it("generates a valid PDF for an empty document", () => {
    const bytes = wasm.generate_pdf(JSON.stringify(emptyDoc));
    const header = new TextDecoder().decode(bytes.slice(0, 5));
    expect(header).toBe("%PDF-");
  });

  it("generates a larger PDF when content is present", () => {
    const emptyBytes = wasm.generate_pdf(JSON.stringify(emptyDoc));
    const contentBytes = wasm.generate_pdf(JSON.stringify(docWithParagraph));
    expect(contentBytes.length).toBeGreaterThan(emptyBytes.length);
  });

  it("throws on invalid JSON", () => {
    expect(() => wasm.generate_pdf("not json")).toThrow();
  });
});
