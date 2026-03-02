interface LexicalPdfApi {
  generatePdf(
    doc: unknown,
    config?: unknown,
    images?: Record<string, Uint8Array>,
  ): Promise<Uint8Array>;
  version(): Promise<string>;
  init(): Promise<void>;
  createPdfWorker(workerUrl?: string | URL): {
    generatePdf(
      doc: unknown,
      config?: unknown,
      images?: Record<string, Uint8Array>,
    ): Promise<Uint8Array>;
    version(): Promise<string>;
    terminate(): void;
  };
}

interface Window {
  lexicalPdf: LexicalPdfApi;
}
