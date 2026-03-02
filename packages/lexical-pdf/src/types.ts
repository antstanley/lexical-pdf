export interface PdfConfig {
  page?: Partial<PageConfig>;
  title?: string;
  author?: string;
}

export interface PageConfig {
  size?: "A4" | "Letter" | "Legal";
  margins?: Partial<Margins>;
  orientation?: "Portrait" | "Landscape";
}

export interface Margins {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

// Lexical's SerializedEditorState — we accept `unknown` since
// the Rust side does the real validation via serde.
export type SerializedEditorState = unknown;
