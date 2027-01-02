// What people change in a team, in the dashboard or through their AI, for the team's admins. Only team work is written down:
// the team itself, its event types and its bookings, never someone's own. No guest's name, email or answer is kept here.
// Rust does the work (crates/server/src/team_log.rs).
import { NEEDS_OK } from "../assistant/shapes.ts";
import { type Env, type User } from "../bookings/booking.ts";
import { hosted } from "../auth/auth.ts";
import { ask, forRust, run } from "../rust/engine.ts";
import { teamFor, teamsOf } from "./teams.ts";

/** Every tool that can change something in a team, and what it's about. A test fails when a new tool isn't sorted. Rust says each in words. */
export const LOGGED: Record<string, "team" | "type" | "booking"> = {
  create_team: "team", rename_team: "team", set_team_address: "team", invite_member: "team", revoke_invite: "team", join_team: "team",
  set_member_role: "team", remove_member: "team", set_team_rules: "team", suspend_member: "team", reactivate_member: "team",
  create_event_type: "type", update_event_type: "type", delete_event_type: "type",
  book: "booking", mark_coming: "booking", keep_booking: "booking", mark_no_show: "booking", approve_booking: "booking",
  decline_booking: "booking", reschedule_booking: "booking", cancel_booking: "booking",
};

type Entry = { team: string; target?: string; member?: string; detail?: string; was?: { id: string; now: Record<string, unknown> } };

/** What a change is about, looked up first, as the change can delete it. Null when it's not team work. */
export async function aboutTeam(env: Env, user: User, tool: string, a: Record<string, unknown>): Promise<Entry | null> {
  const kind = Object.hasOwn(LOGGED, tool) && LOGGED[tool];
  // Renaming isn't possible on the hosted app, and its own answer says so.
  if (!kind || (tool === "rename_team" && hosted(env))) return null;
  // The new team's id, and the one an invite is for, are only known afterwards.
  const team = kind !== "team" || tool === "create_team" || tool === "join_team" ? ""
    : (typeof a.team_id === "string" ? a.team_id : "") || await teamsOf(env, user).then((l) => l.length === 1 ? l[0].id : "");
  return ask((rust) => rust.about_team(env.DB, kind, tool, forRust(a), team));
}

/** Writes the change down once it's done. One that only asked to be confirmed, or changed nothing, isn't. */
export async function logTeam(env: Env, user: User, tool: string, entry: Entry, out: unknown) {
  const o = (out ?? {}) as { status?: unknown; id?: string; team_id?: string; changed?: boolean; already?: boolean };
  if (o.status === NEEDS_OK || o.changed === false || o.already) return;
  await run((rust) => rust.log_team(env.DB, forRust({ tool, actor: user.id, via: user.token_name, entry, team: tool === "create_team" ? o.id : o.team_id })));
}

type Line = { id: number; at: string; who: string; with_ai?: string; what: string; meeting?: string };
/** What changed in a team, newest first, for its admins. */
export async function listTeamLog(env: Env, user: User, a: { team_id?: unknown; member_id?: unknown; before?: unknown }) {
  const t = await teamFor(env, user, a.team_id, true), before = Number(a.before);
  return ask<{ entries: Line[]; older?: number }>((rust) => rust.list_team_log(env.DB, t.id, before > 0 ? before : Number.MAX_SAFE_INTEGER, a.member_id === undefined ? undefined : String(a.member_id)));
}

export const tidyTeamLog = (env: Env, now = Date.now()) => run((rust) => rust.tidy_team_log(env.DB, now));
