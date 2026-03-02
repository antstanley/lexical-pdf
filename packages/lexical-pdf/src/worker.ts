// Self-contained worker: loads WASM and handles messages.
import wasmInit, { generate_pdf, version } from "../wasm/lexical_pdf.js";

let ready: Promise<unknown> | null = null;

function ensureInit(): Promise<unknown> {
  if (!ready) {
    ready = wasmInit();
  }
  return ready!;
}

interface WorkerRequest {
  id: number;
  type: "generatePdf" | "version";
  payload?: string;
}

interface WorkerResponse {
  id: number;
  result?: Uint8Array | string;
  error?: string;
}

self.onmessage = async (event: MessageEvent<WorkerRequest>) => {
  const { id, type, payload } = event.data;

  try {
    await ensureInit();

    let result: Uint8Array | string;
    switch (type) {
      case "generatePdf":
        result = new Uint8Array(generate_pdf(payload!));
        break;
      case "version":
        result = version();
        break;
      default:
        throw new Error(`Unknown message type: ${type}`);
    }

    const response: WorkerResponse = { id, result };
    // Transfer the buffer for zero-copy
    if (result instanceof Uint8Array) {
      self.postMessage(response, { transfer: [result.buffer] });
    } else {
      self.postMessage(response);
    }
  } catch (err) {
    const response: WorkerResponse = {
      id,
      error: err instanceof Error ? err.message : String(err),
    };
    self.postMessage(response);
  }
};
