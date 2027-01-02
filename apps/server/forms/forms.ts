// Routing forms: a few questions on a public page, then each visitor goes to the right event type, a page or a message.
// Rust does the work (crates/server/src/forms.rs).
import type { Env, FromForm, User } from "../bookings/booking.ts";
import type { Answer, Question } from "../events/questions.ts";
import type { Action, Rule } from "../events/routing.ts";
import { ask, forRust, now, run } from "../rust/engine.ts";

export const PAGE = 50;
const DAY = 86_400_000;

export type Form = { id: string; user_id: string; slug: string; title: string; fields: Question[]; rules: Rule[]; fallback: Action; active: number; created_at: number; updated_at: number };
type Input = { slug?: unknown; title?: unknown; fields?: unknown; rules?: unknown; fallback?: unknown; active?: unknown };
type Shape = Omit<Form, "user_id" | "active" | "updated_at"> & { url: string; active: boolean; /** Visitors these would send there get the last step instead. */ deleted_event_types?: number };
type Response = { id: string; answers: Answer[]; outcome: string; target: string | null; booking_id: string | null; created_at: number };

export const formOf = (env: Env, user: User, id: unknown) => ask<Form>((rust) => rust.form_of(env.DB, user, String(id ?? "")));
export const createForm = (env: Env, user: User, a: Input) => run<Shape>((rust) => rust.create_form(env, user, forRust(a)));
export const updateForm = (env: Env, user: User, a: Input & { id?: unknown }) => run<Shape>((rust) => rust.update_form(env, user, forRust(a)));
/** Without confirm it only says what would go. Bookings made from the form keep their copy of the answers. */
export const deleteForm = (env: Env, user: User, id: unknown, confirm: boolean) =>
  ask<{ id: string; title: string; responses: number; deleted?: true }>((rust) => rust.delete_form(env.DB, user, String(id ?? ""), confirm));
export const listForms = (env: Env, user: User) => run<(Shape & { this_month: { responses: number; booked: number } })[]>((rust) => rust.list_forms(env, user));
/** What visitors answered, newest first, a page at a time. */
export const listResponses = (env: Env, user: User, a: { form_id?: unknown; show?: unknown; offset?: unknown }) =>
  run<Response[]>((rust) => rust.list_responses(env.DB, user, String(a.form_id ?? ""), a.show === undefined ? undefined : String(a.show), PAGE, Math.max(0, Math.floor(Number(a.offset) || 0))));
/** Where these answers would lead, for a saved form or one still being written. Stores nothing and tells nobody. */
export const testForm = (env: Env, user: User, a: Input & { id?: unknown; answers?: unknown }) =>
  ask<{ matched_rule: number | null; goes_to: Action & { event_title?: string } }>((rust) => rust.test_form(env, user, forRust(a), a.answers));

/** The form at a public address, or null. */
export const findForm = (env: Env, handle: string, slug: string): Promise<{ user: User; form: Form } | null> => run((rust) => rust.find_form(env.DB, handle, slug));
/** A visitor sends a form: their answers are kept for the owner, and they're told where to go. */
export const submitForm = (env: Env, handle: string, slug: string, given: unknown) =>
  ask<{ url: string; outside?: true } | { message: string }>((rust) => rust.submit_form(env, handle, slug, given));
/** A visitor's answers on their way into a booking of the event type the form sent them to: used once, within a day.
 * Null when they can't be used. The booking then goes ahead without them, as anyone can book that event type directly. */
export const responseFor = async (env: Env, user: User, eventTypeId: string, id: unknown) =>
  typeof id === "string" && id.startsWith("fr_") ? ask<FromForm | null>((rust) => rust.response_for(env.DB, user, eventTypeId, id)) : null;
/** What the booking page can fill in already: name, email, phone, and any question with the same words. */
export const prefill = (r: FromForm, questions: Question[]): { id: string; name: string; email: string; phone: string; answers: Record<string, string> } =>
  now((rust) => rust.prefill(forRust(r), questions));

/** How many days answers from visitors who never booked are kept. */
export const keepDays = (env: Env) => (Number(env.FORM_RETENTION_DAYS) > 0 ? Number(env.FORM_RETENTION_DAYS) : 180);
/** Deletes those older than that, some at a time. */
export const tidyForms = (env: Env, now = Date.now()) => run((rust) => rust.tidy_forms(env.DB, now - keepDays(env) * DAY));
/** Every form and answer, for the owner's export. */
export const allForms = (env: Env, user: User) => run<{ forms: Omit<Form, "user_id">[]; form_responses: (Response & { form_id: string })[] }>((rust) => rust.all_forms(env.DB, user));
