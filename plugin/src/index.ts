import { fileURLToPath } from "node:url"
import { isAbsolute } from "node:path"
import { Integration, Plugin, Provider } from "@opencode/plugin"
import { authorization, inventory, providerID, request, serviceOrigin } from "./config"
import { registerDelegation } from "./delegation"
import { subscriptionRequest } from "./subscription-request"

export default Plugin.define({
  id: "openai-proxy.codex",
  async setup(ctx) {
    // Host compatibility: stable OpenCode 2.x from 2.2.0 onward (2.0.x/2.1.x
    // cannot materialize plugin-registered providers — upstream #42856), and
    // OpenCode (Rune) desktop dev builds, which report their own 0.x version.
    // Unknown version strings fall through to API feature detection instead of
    // disabling the provider outright.
    const version = /^\s*(\d+)\.(\d+)\.(\d+)(?:[-+][0-9A-Za-z.+-]*)?\s*$/.exec(ctx.app.version)
    if (version) {
      const major = Number(version[1])
      const minor = Number(version[2])
      const rune = major === 0
      if (!rune && (major !== 2 || minor < 2)) {
        throw new Error("This provider requires OpenCode >=2.2.0 or OpenCode (Rune); 2.0.x/2.1.x cannot materialize plugin providers")
      }
    } else {
      console.warn(`[openai-proxy] Unrecognized host version ${JSON.stringify(ctx.app.version)}; relying on API feature detection`)
    }
    for (const [domain, method] of [["provider", "transform"], ["integration", "transform"], ["session", "hook"], ["command", "transform"]] as const) {
      const api = (ctx as unknown as Record<string, Record<string, unknown>>)[domain]
      if (typeof api?.[method] !== "function") {
        throw new Error(`This provider requires the OpenCode V2 plugin API (ctx.${domain}.${method} is unavailable on ${ctx.app.version})`)
      }
    }
    const origin = serviceOrigin()
    const prefix = "/api/v1/drivers/codex/v1"
    const baseURL = new URL(prefix, origin).href
    const integrationID = Integration.ID.make("openai-proxy")
    const connection = () => ctx.integration.connection.active(integrationID)
    let models = await inventory()
    let activeConnection = await connection()
    let ownsProvider = false

    await ctx.provider.transform(editor => {
      ownsProvider = !editor.get(providerID)
      if (!ownsProvider) return
      editor.add({
        info: { ...Provider.Info.empty(providerID), integrationID, name: "Codex via openai-proxy",
          activation: "enabled", package: "@opencode/ai/providers/openai-compatible",
          settings: { baseURL, apiKey: "proxy-scoped" } },
        models, ...(activeConnection ? { sourceConnection: activeConnection } : {}),
      })
    })
    await ctx.integration.transform(editor => {
      editor.method.update({integrationID, method:{type:"env", names:["PROXY_CONSOLE_TOKEN"]}})
      if (["localhost","127.0.0.1","[::1]"].includes(origin.hostname) &&
          isAbsolute(process.env.OPENAI_PROXY_LOGIN_HOME ?? "") && isAbsolute(process.env.OPENAI_PROXY_LOGIN_BINARY ?? "")) {
        editor.method.update({ integrationID, method:{type:"command",id:"codex-login",
          label:"Sign in with the local Codex owner",
          command:[process.execPath,fileURLToPath(new URL("./login.mjs",import.meta.url))]}})
      }
    })
    for (const kind of ["context", "compaction", "generate"] as const) {
      await ctx.session.hook(kind, event => {
        if (ownsProvider) event.tools = {}
      }, { providerID })
    }
    await ctx.session.hook("http.request", async event => {
      const url = new URL(event.request.url)
      if (url.origin === origin.origin && url.pathname.startsWith(prefix + "/")) {
        event.request = event.request.method === "POST" && url.pathname === prefix + "/chat/completions"
          ? await subscriptionRequest(event.request)
          : new Request(event.request, { redirect: "error" })
        event.request.headers.set("authorization", authorization())
      }
    }, { providerID })
    let lastGeneration = ""
    let lastInventory = ""
    let pending: Promise<void> | undefined
    const refresh = () => pending ??= (async () => {
      const response = await request("/api/v1/me/connection")
      const state = response.ok ? await response.json() : {}
      const generation = JSON.stringify([response.status, state.generation, state.status])
      // Reload when the connection changes, when no usable model is
      // registered, or when the inventory itself changes — e.g. the native
      // picker coming online after a proxy restart replaced the static
      // fallback, or the plan gaining a model.
      const next = await inventory()
      const signature = next.map(model => `${model.id}:${model.limit.context}:${model.limit.output}`).join(",")
      if (generation !== lastGeneration || signature !== lastInventory || !next.some(model => model.enabled)) {
        activeConnection = await connection()
        models = next
        await ctx.provider.reload()
        lastGeneration = generation
        lastInventory = signature
      }
    })().finally(() => { pending = undefined })
    await ctx.command.transform(editor => {
      editor.add({ name: "codex-reconcile", description: "Refresh this connection after signing in with Codex.",
        execute: async () => {
          const response = await request("/api/v1/me/connection/reload", { method: "POST", headers: {"content-type":"application/json"}, body:"{}" })
          if (!response.ok) throw new Error("Codex connection reload was rejected")
          await refresh()
        },
      })
    })
    await registerDelegation(ctx, async (call, signal) => {
      const response = await request("/api/v1/drivers/codex/delegate", {
        method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(call), signal,
      })
      if (!response.ok) throw new Error("The service rejected this delegation")
      const body = await response.json()
      if (typeof body.text !== "string") throw new Error("Invalid delegation response")
      return body.text
    })
    const timer = setInterval(() => { void refresh().catch(() => undefined) }, 5000)
    timer.unref()
    return () => clearInterval(timer)
  },
})
