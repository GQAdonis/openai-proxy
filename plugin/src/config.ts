import { Model, Provider } from "@opencode/plugin"
import { serviceToken } from "./service-token"

export const providerID = Provider.ID.make("codex")

export function serviceOrigin(): URL {
  const url = new URL(process.env.PROXY_CONSOLE_URL ?? "http://127.0.0.1:8181")
  const loopback = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname)
  if (url.username || url.password || url.pathname !== "/" || url.search || url.hash ||
      !(url.protocol === "https:" || (loopback && url.protocol === "http:"))) {
    throw new Error("Configure a trusted service origin with HTTPS or loopback HTTP")
  }
  return url
}

export function authorization(): string {
  return `Bearer ${serviceToken()}`
}

export function request(path: string, init: RequestInit = {}): Promise<Response> {
  const headers = new Headers(init.headers)
  headers.set("authorization", authorization())
  return fetch(new URL(path, serviceOrigin()), {
    ...init, headers, redirect: "error", signal: init.signal ?? AbortSignal.timeout(5000),
  })
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null

function model(entry: unknown) {
  if (!isRecord(entry) || typeof entry.id !== "string" || !/^[a-zA-Z0-9._-]{1,128}$/.test(entry.id)) return []
  const id = Model.ID.make(entry.id)
  const info = Model.Info.default(providerID, id)
  return [{
    ...info, name: entry.id,
    capabilities: { tools: false, input: ["text"], output: ["text"] },
    limit: {
      context: typeof entry.context_length === "number" ? entry.context_length : info.limit.context,
      output: typeof entry.max_output_tokens === "number" ? entry.max_output_tokens : info.limit.output,
    },
  }]
}

/// Last-resort inventory: the GPT-6 family currently available to
/// ChatGPT-plan (Max/Pro) Codex accounts. Used only when neither the console
/// projection nor the legacy models endpoint can be reached, so the provider
/// never registers an empty model picker. Limits mirror `model_catalog.rs`.
const FALLBACK_INVENTORY = [
  { id: "gpt-6.2-astra", context_length: 1_050_000, max_output_tokens: 128_000 },
  { id: "gpt-6.2-sol", context_length: 1_050_000, max_output_tokens: 128_000 },
  { id: "gpt-6.1-sol", context_length: 1_050_000, max_output_tokens: 128_000 },
  { id: "gpt-6.1-terra", context_length: 1_050_000, max_output_tokens: 128_000 },
  { id: "gpt-6-astra", context_length: 1_050_000, max_output_tokens: 128_000 },
  { id: "gpt-6-sol", context_length: 1_050_000, max_output_tokens: 128_000 },
  { id: "gpt-6-luna", context_length: 1_050_000, max_output_tokens: 128_000 },
]

async function fetchModels(path: string) {
  try {
    const response = await request(path)
    if (!response.ok) return []
    const payload: unknown = await response.json()
    return isRecord(payload) && Array.isArray(payload.data) ? payload.data.flatMap(model) : []
  } catch {
    return []
  }
}

export async function inventory() {
  // The console projection serves the account's native Codex `model/list`
  // picker inventory; the legacy endpoint carries the same rows with a
  // catalogue fallback. Static GPT-6 entries keep the picker populated when
  // the service is offline or running a pre-console build.
  for (const path of ["/api/v1/drivers/codex/v1/models", "/v1/models"]) {
    const models = await fetchModels(path)
    if (models.length) return models
  }
  return FALLBACK_INVENTORY.flatMap(model)
}
