import type { PdfConfig, SerializedEditorState } from './types.js';

export interface PdfWorker {
  generatePdf(
    doc: SerializedEditorState,
    config?: Partial<PdfConfig>,
    images?: Record<string, Uint8Array>,
  ): Promise<Uint8Array>;
  version(): Promise<string>;
  terminate(): void;
}

export function createPdfWorker(workerUrl?: string | URL): PdfWorker {
  const worker = new Worker(
    workerUrl ?? new URL('./worker.mjs', import.meta.url),
    { type: 'module' },
  );

  let nextId = 0;
  const pending = new Map<number, { resolve: (v: any) => void; reject: (e: Error) => void }>();

  worker.onmessage = (event) => {
    const { id, result, error } = event.data;
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (error) {
      entry.reject(new Error(error));
    } else {
      entry.resolve(result);
    }
  };

  function request(type: string, payload?: string): Promise<any> {
    return new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      worker.postMessage({ id, type, payload });
    });
  }

  return {
    async generatePdf(doc, config, images) {
      const json = JSON.stringify({ doc, config, images });
      return request('generatePdf', json);
    },
    async version() {
      return request('version');
    },
    terminate() {
      worker.terminate();
      for (const [, { reject }] of pending) {
        reject(new Error('Worker terminated'));
      }
      pending.clear();
    },
  };
}
