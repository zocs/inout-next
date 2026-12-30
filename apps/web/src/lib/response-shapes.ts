import type { Entry, EntryList, Product, ServerContext, ServerStatus } from "./contracts";

type ObjectValue = Record<string, unknown>;
function object(value: unknown): value is ObjectValue {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}
function strings(value: unknown): value is string[] {
  return Array.isArray(value) && value.every(item => typeof item === "string");
}
function flags(value: unknown, required: string[], optional: string[] = []): boolean {
  return object(value) && required.every(key => typeof value[key] === "boolean")
    && optional.every(key => value[key] === undefined || typeof value[key] === "boolean");
}
function product(value: unknown): value is Product {
  return object(value) && ["name", "slug", "description", "version", "application_id", "repository"].every(key => typeof value[key] === "string");
}
function number(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= 0;
}
export function serverStatus(value: unknown): value is ServerStatus {
  return object(value) && product(value.product) && typeof value.auth_required === "boolean";
}
export function serverContext(value: unknown): value is ServerContext {
  return object(value) && product(value.product) && typeof value.root_label === "string" && strings(value.modules)
    && flags(value.permissions, ["list", "download", "upload", "manage"], ["rename", "delete"])
    && flags(value.capabilities, ["file_move", "directory_move", "directory_copy"], ["inline_preview"])
    && object(value.limits) && number(value.limits.max_upload_bytes)
    && (value.ports === undefined || object(value.ports) && [value.ports.files,value.ports.tools].every(port => port === null || typeof port === "number" && Number.isInteger(port) && port >= 1 && port <= 65535));
}
export function entry(value: unknown): value is Entry {
  return object(value) && typeof value.name === "string" && typeof value.path === "string"
    && (value.kind === "file" || value.kind === "directory")
    && (value.size === null || number(value.size)) && (value.modified === null || number(value.modified));
}
export function entryList(value: unknown): value is EntryList {
  return object(value) && typeof value.path === "string" && Array.isArray(value.entries) && value.entries.every(entry);
}
export function entryResult(value: unknown): value is { entry: Entry } {
  return object(value) && entry(value.entry);
}
