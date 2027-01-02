// Polls: the owner offers a few open times, a group says which work, and the owner books one. Times aren't held in the meantime.
// Rust does the work (crates/server/src/polls.rs).
import type { Env, EventType, User } from "../bookings/booking.ts";
import { ask, forRust, run } from "../rust/engine.ts";

// What the tools say about these. Rust checks the same ones.
export const MIN_TIMES = 2, MAX_TIMES = 10;

export type Choice = "yes" | "maybe" | "no";
export type Poll = { hide_guests: number; id: string; user_id: string; event_type_id: string; title: string; token: string; status: "open" | "booked" | "closed"; option_id: string | null; closes_at: number | null; created_at: number; closed_at: number | null };
export type Option = { id: string; poll_id: string; start_utc: number };
type Shown = { id: string; title: string; url: string; status: Poll["status"]; closes_at: string | null; hide_guests: boolean };
type Input = Record<string, unknown>;

export const createPoll = (env: Env, owner: User, a: Input) => ask<OwnPoll>((rust) => rust.create_poll(env, owner, forRust(a)));
/** Newest first, with how many people answered. */
export const listPolls = (env: Env, owner: User) =>
  ask<(Shown & { event_title: string; times: number; votes: number; booked: string | null; created_at: string })[]>((rust) => rust.list_polls(env, owner));
type OwnPoll = Shown & { event_type: Pick<EventType, "id" | "slug" | "title" | "minutes">;
  /** free is null when the poll is over, or the calendar couldn't be checked just now. */
  options: { id: string; start: string; yes: number; maybe: number; no: number; free: boolean | null; booked: boolean }[];
  voters: { untrusted: string; list: { id: string; name: string; email: string; timezone: string | null; answers: Record<string, Choice> }[] }; answers_kept: string };
/** One poll with everyone's answers, for its owner. */
export const getPoll = (env: Env, owner: User, id: unknown) => ask<OwnPoll>((rust) => rust.get_poll(env, owner, String(id ?? "")));
export const updatePoll = (env: Env, owner: User, a: Input) => ask<OwnPoll>((rust) => rust.update_poll(env, owner, forRust(a)));
export const closePoll = (env: Env, owner: User, id: unknown, confirmed: boolean) => ask<object>((rust) => rust.close_poll(env.DB, owner, String(id ?? ""), confirmed));
/** Books one of the poll's times for the people picked, or for everyone who said yes or if needed. Each email is invited once. Unconfirmed, says who that would be. */
export const confirmPoll = (env: Env, owner: User, a: Input, confirmed: boolean) => ask<object>((rust) => rust.confirm_poll(env, owner, forRust(a), confirmed));

/* The public side. Only counts are shown: who answered, and how, is the owner's. */

export type PollView = { poll: Poll; user: User; et: EventType; options: (Option & { yes: number; maybe: number; no: number; free: boolean })[];
  /** Whether answers are being taken. */ open: boolean;
  /** Whether the owner's calendar could be checked. */ checked: boolean;
  /** Whether the people booked will see each other on the invite. */ seen: boolean;
  /** The answer this private link belongs to. */ mine: { name: string; email: string; choices: Record<string, Choice> } | null };
/** What the poll's page shows, or null when the link is wrong. `edit` is the private part of a link that changes one answer. */
export const viewPoll = (env: Env, token: string, edit?: string): Promise<PollView | null> => run((rust) => rust.view_poll(env, token, edit));
/** Takes an answer, or changes one through its private link. Nothing is emailed: an address typed here isn't checked. */
export const vote = (env: Env, token: string, a: Input) => ask<{ changed: boolean; edit: string }>((rust) => rust.vote(env, token, forRust(a)));

/** Closes polls whose times have all passed, and deletes answers a while after a poll is over. */
export const tidyPolls = (db: D1Database, now = Date.now()) => run((rust) => rust.tidy_polls(db, now));
/** Every poll with its times and answers, for the owner's export. */
export const allPolls = (env: Env, owner: User) => ask<object[]>((rust) => rust.all_polls(env.DB, owner));
