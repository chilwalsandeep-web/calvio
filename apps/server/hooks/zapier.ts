// What Zapier can do with a Zapier key: hear about bookings, look things up, and make a single-use link.
// Nothing here books, moves or cancels. A Zap runs with nobody there to ask first. This file checks the key, and Rust does the work (crates/server/src/zapier.rs).
import { overLimit, UserError, type Env } from "../bookings/booking.ts";
import { keyOwner } from "../auth/auth.ts";
import { runTool } from "../assistant/mcp.ts";
import { ask, forRust } from "../rust/engine.ts";

export async function zapierApi(req: Request, env: Env, parts: string[], url: URL): Promise<Response> {
  const user = await keyOwner(req, env), json = (b: unknown, status = 200) => Response.json(b, { status, headers: { "Cache-Control": "no-store" } });
  if (!user) return json({ error: "That Zapier key doesn't work. Make a new one in Settings." }, 401);
  if (await overLimit(env.DB, "zapier:" + user.id, 120)) throw new UserError("Too many requests. Wait a minute and try again.", 429);
  const sent = req.method === "POST" ? forRust(await req.json().catch(() => null)) : undefined;
  const { status, body } = await ask<{ status: number; body: unknown }>((rust) => rust.zapier(env, user, req.method, parts.slice(2), url.searchParams, sent, (name, args) => runTool(env, user, name, args, false)));
  return json(body, status);
}
