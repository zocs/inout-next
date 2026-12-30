import type { Entry, EntryList, Operation, ServerContext, ServerStatus, SharedText } from "./contracts";
import { entry as validEntry, entryList, entryResult, serverContext, serverStatus } from "./response-shapes";

export class ApiError extends Error {
  constructor(public code: string, message: string, public status = 0) {
    super(message);
    this.name = "ApiError";
  }
}

function errorFromBody(body: unknown, status: number): ApiError {
  const envelope = body as { error?: { code?: unknown; message?: unknown } } | null;
  if (typeof envelope?.error?.code === "string" && typeof envelope.error.message === "string") {
    return new ApiError(envelope.error.code, envelope.error.message, status);
  }
  return new ApiError("request_failed", "The request failed. Refresh the folder and try again.", status);
}

function matchesPath(entry: Entry, path: string): boolean {
  return entry.path === path && entry.name === path.slice(path.lastIndexOf("/") + 1);
}

function resultAt(path: string) {
  return (value: unknown): value is { entry: Entry } => entryResult(value) && matchesPath(value.entry, path);
}

export class FileApi {
  private async request<T>(path: string, options: RequestInit = {}, validate?: (value: unknown) => value is T): Promise<T> {
    let response: Response;
    try {
      response = await fetch("/api/v1" + path, { ...options, credentials: "same-origin" });
    } catch (error) {
      if (error instanceof DOMException && error.name === "AbortError") throw error;
      throw new ApiError("connection_lost", "Cannot reach the sharing device. Check the connection and try again.");
    }
    let body: unknown;
    if (response.status !== 204) {
      try { body = await response.json(); }
      catch (error) {
        if (error instanceof DOMException && error.name === "AbortError") throw error;
        if (response.ok) throw new ApiError("unreadable_response", "The device returned an unreadable response. Refresh and try again.", response.status);
        body = null;
      }
    }
    if (!response.ok) throw errorFromBody(body, response.status);
    if (response.status !== 204 && (body === null || typeof body !== "object" || Array.isArray(body))) {
      throw new ApiError("unreadable_response", "The device returned an unreadable response. Refresh and try again.", response.status);
    }
    if (validate && !validate(body)) {
      throw new ApiError("unreadable_response", "The device returned an unreadable response. Refresh and try again.", response.status);
    }
    return body as T;
  }

  sharedText(): Promise<SharedText> { return this.request("/tools/text", {}, sharedTextShape); }
  publishText(text: string, expected_revision: number): Promise<SharedText> { return this.json("/tools/text", "PUT", { text, expected_revision }, sharedTextShape); }
  status(): Promise<ServerStatus> { return this.request("/status", {}, serverStatus); }
  context(): Promise<ServerContext> { return this.request("/context", {}, serverContext); }
  login(key: string): Promise<void> { return this.json("/session", "POST", { key }); }
  logout(): Promise<void> { return this.request("/session", { method: "DELETE" }); }
  entries(path: string, signal?: AbortSignal): Promise<EntryList> {
    return this.request("/entries?path=" + encodeURIComponent(path), { signal }, (value): value is EntryList =>
      entryList(value) && value.path === path && value.entries.every(entry =>
        entry.name.length > 0 && !entry.name.includes("/")
        && entry.path === (path ? `${path}/${entry.name}` : entry.name)));
  }
  mkdir(path: string): Promise<{ entry: Entry }> { return this.json("/directories", "POST", { path }, resultAt(path)); }
  operate(action: Operation, source: string, destination: string): Promise<{ entry: Entry }> {
    return this.json("/operations", "POST", { action, source, destination }, resultAt(destination));
  }
  remove(path: string, recursive: boolean): Promise<void> {
    return this.request("/entries?path=" + encodeURIComponent(path) + "&recursive=" + recursive, { method: "DELETE" });
  }
  downloadUrl(path: string): string { return "/api/v1/content?path=" + encodeURIComponent(path); }
  /** Bounded authenticated bytes for an isolated local PDF renderer. */
  async previewData(path: string, limit: number, signal: AbortSignal, revision: number): Promise<Uint8Array> {
    const response = await fetch(this.downloadUrl(path) + "&rev=" + revision, { headers: { range: "bytes=0-" + (limit - 1) }, credentials: "same-origin", signal });
    if (!response.ok) throw errorFromBody(await response.json().catch(() => null), response.status);
    const total = Number(response.headers.get("content-range")?.split("/")[1] ?? response.headers.get("content-length"));
    if (total > limit || !response.body) { await response.body?.cancel(); throw new ApiError("too_large", "PDF preview is too large"); }
    const reader = response.body.getReader(); const chunks: Uint8Array[] = []; let size = 0;
    try {
      for (;;) {
        const {done, value} = await reader.read(); if (done) break;
        size += value.length;
        if (size > limit) { await reader.cancel(); throw new ApiError("too_large", "PDF preview is too large"); }
        chunks.push(value);
      }
    } catch (error) { await reader.cancel().catch(() => {}); throw error; }
    const bytes = new Uint8Array(size); let offset = 0;
    for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
    return bytes;
  }
  /** The same authorized download, presented inline for the server's allow-listed inert types. */
  previewUrl(path: string, revision?: number): string {
    // Browsers retain decoded media by URL even after its DOM node is replaced.
    // A successful folder refresh supplies a new local cache identity.
    return this.downloadUrl(path) + (revision === undefined ? "" : `&rev=${revision}`) + "&inline=1";
  }
  /** Reads at most `limit` leading bytes. Anything the server does not present as inline text is unsupported. */
  async previewText(path: string, limit: number, signal?: AbortSignal, revision?: number): Promise<TextPreview | null> {
    let response: Response;
    try {
      response = await fetch(this.previewUrl(path, revision), { headers: { range: `bytes=0-${limit - 1}` }, credentials: "same-origin", signal });
    } catch (error) {
      if (error instanceof DOMException && error.name === "AbortError") throw error;
      throw new ApiError("connection_lost", "Cannot reach the sharing device. Check the connection and try again.");
    }
    if (!response.ok) throw errorFromBody(await response.json().catch(() => null), response.status);
    if (!response.headers.get("content-type")?.startsWith("text/plain") || !response.body) { await response.body?.cancel(); return null; }
    // The bound holds even if a server ignores Range and answers with the whole file.
    const reader = response.body.getReader();
    const bytes = new Uint8Array(limit);
    let length = 0, complete = false;
    while (length < limit) {
      const { done, value } = await reader.read();
      if (done) { complete = true; break; }
      const chunk = value.subarray(0, limit - length);
      bytes.set(chunk, length); length += chunk.length;
      if (chunk.length < value.length) break;
    }
    if (!complete) await reader.cancel().catch(() => undefined);
    const total = Number(response.headers.get("content-range")?.split("/")[1]);
    const content = bytes.subarray(0, length);
    if (content.includes(0)) return null;
    // Streaming mode withholds a multi-byte character cut by the byte limit.
    return { text: new TextDecoder("utf-8").decode(content, { stream: true }), truncated: Number.isFinite(total) ? total > length : !complete };
  }

  private json<T>(path: string, method: string, body: unknown, validate?: (value: unknown) => value is T): Promise<T> {
    return this.request(path, { method, headers: { "content-type": "application/json" }, body: JSON.stringify(body) }, validate);
  }
}

export interface TextPreview { text: string; truncated: boolean }

export interface UploadProgress { sent: number; total: number; finalizing: boolean }

export function sendFile(file: File, path: string, onProgress: (progress: UploadProgress) => void) {
  const xhr = new XMLHttpRequest();
  const promise = new Promise<Entry>((resolve, reject) => {
    xhr.open("PUT", "/api/v1/content?path=" + encodeURIComponent(path));
    xhr.setRequestHeader("content-type", "application/octet-stream");
    xhr.withCredentials = true;
    xhr.upload.onprogress = (event) => onProgress({ sent: event.loaded, total: file.size, finalizing: false });
    xhr.upload.onload = () => onProgress({ sent: file.size, total: file.size, finalizing: true });
    xhr.onload = () => {
      let body: unknown;
      try { body = JSON.parse(xhr.responseText); } catch { body = null; }
      if (xhr.status !== 201) { reject(errorFromBody(body, xhr.status)); return; }
      const entry = (body as { entry?: Entry } | null)?.entry;
      if (!validEntry(entry) || !matchesPath(entry, path) || entry.kind !== "file"
        || (entry.size !== null && entry.size !== file.size)) { reject(new ApiError("invalid_response", "The server did not confirm that the file was saved.")); return; }
      resolve(entry);
    };
    xhr.onerror = () => reject(new ApiError("connection_lost", "Upload interrupted. Refresh the folder to check whether it was saved, then try again."));
    xhr.onabort = () => reject(new ApiError("canceled", "Canceled"));
    xhr.send(file);
  });
  return { promise, cancel: () => xhr.abort() };
}

function sharedTextShape(value: unknown): value is SharedText {
  if (!value || typeof value !== "object") return false;
  const row = value as SharedText;
  return typeof row.text === "string" && new TextEncoder().encode(row.text).length <= 32768 && Number.isSafeInteger(row.revision) && row.revision >= 0 && Number.isSafeInteger(row.updated_ms) && row.updated_ms >= 0;
}
