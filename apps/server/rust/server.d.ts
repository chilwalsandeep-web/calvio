/* tslint:disable */
/* eslint-disable */
import type { Env, User } from "../bookings/booking.ts";


export function __wbg_reset_state(): void;

/**
 * What a change is about, looked up first, as the change can delete it. null when it's not team work.
 * `kind` is what the tool changes, and `team` the team, where it's already known.
 */
export function about_team(db: D1Database, kind: string, tool: string, args: string, team: string): Promise<string>;

/**
 * The secret is returned only here and when it's rolled.
 */
export function add_webhook(env: Env, user: User, a: string): Promise<string>;

export function add_workflow(env: Env, user: User, a: string): Promise<string>;

/**
 * Every form and answer, for the owner's export.
 */
export function all_forms(db: D1Database, user: User): Promise<any>;

/**
 * Every poll with its times and answers, for the owner's export.
 */
export function all_polls(db: D1Database, owner: User): Promise<string>;

export function check_hook_events(v: string): string[];

/**
 * Public https addresses only, so a webhook can't reach this server, the account service or a private network.
 */
export function check_hook_url(v: string, env: Env): string;

export function check_workflow(env: Env, user: User, a: string, cur?: string | null): Promise<string>;

export function close_poll(db: D1Database, owner: User, id: string, confirmed: boolean): Promise<string>;

/**
 * Books one of the poll's times for the people picked, or for everyone who said yes or if needed. Each email is invited once. Unconfirmed, says who that would be.
 */
export function confirm_poll(env: Env, owner: User, a: string, confirmed: boolean): Promise<string>;

export function create_form(env: Env, user: User, a: string): Promise<any>;

export function create_poll(env: Env, owner: User, a: string): Promise<string>;

/**
 * Without confirm it only says what would go. Bookings made from the form keep their copy of the answers.
 */
export function delete_form(db: D1Database, user: User, id: string, confirm: boolean): Promise<string>;

/**
 * One text to a guest with its variables filled in, and how to stop them. token: what ends their private link.
 */
export function fill_text(body: string, user: User, event: string, booking: string, site: string, token: string): string;

/**
 * The form at a public address, or null.
 */
export function find_form(db: D1Database, handle: string, slug: string): Promise<any>;

/**
 * Sends what's due, six at a time, so one slow address can't hold up the rest of the batch. Rows are claimed first, so two runs never
 * send the same delivery. Gives back how many were dealt with, failed ones too: the timer asks for another batch after a full one.
 * Those put back for lack of calls don't count.
 */
export function flush_hooks(env: Env, limit: number, ids?: string[] | null): Promise<number>;

/**
 * Takes someone out of the logs of teams they were in, for when their account is deleted: the lines stay, but nothing in them says who it was.
 * Titles and addresses are typed by hand, so one with their name in it goes. Better one too many than their name left behind.
 * The statements to run, as they go in one batch with the rest of the account.
 */
export function forget_in_logs(db: D1Database, user: string, name: string, handles: string[]): Promise<D1PreparedStatement[]>;

export function form_of(db: D1Database, user: User, id: string): Promise<string>;

/**
 * One poll with everyone's answers, for its owner.
 */
export function get_poll(env: Env, owner: User, id: string): Promise<string>;

export function get_workflow(db: D1Database, user: User, id: string): Promise<string>;

export function hook_payload(env: Env, booking: string): Promise<string>;

/**
 * Whole days in the owner's timezone, both ends included, matched on when each meeting starts. The last 30 days unless told otherwise.
 */
export function insights(db: D1Database, ask: string): Promise<string>;

export function list_forms(env: Env, user: User): Promise<any[]>;

/**
 * Newest first, with how many people answered.
 */
export function list_polls(env: Env, owner: User): Promise<string>;

/**
 * What visitors answered, newest first, a page at a time.
 */
export function list_responses(db: D1Database, user: User, form_id: string, show: string | null | undefined, page: number, skip: number): Promise<any[]>;

/**
 * What changed in a team, newest first.
 */
export function list_team_log(db: D1Database, team: string, before: number, member?: string | null): Promise<string>;

export function list_webhooks(db: D1Database, user: User): Promise<string>;

export function list_workflows(env: Env, user: User): Promise<string>;

/**
 * Writes the change down once it's done. One that changed nothing isn't.
 */
export function log_team(db: D1Database, done: string): Promise<void>;

/**
 * Marks a guest as not having come, once. Sends the owner's no-show emails and tells their webhooks.
 */
export function mark_no_show(env: Env, user: User, id: string): Promise<number>;

/**
 * Cloudflare stopped the run from making more calls. Nothing was tried, so it counts against nothing.
 */
export function out_of_calls(e: any): boolean;

/**
 * What the booking page can fill in already: name, email, phone, and any question with the same words.
 */
export function prefill(response: string, questions: Array<any>): any;

/**
 * Finished deliveries hold guests' details, so they go after a month. A page at a time, by the index the queue uses.
 */
export function prune_hooks(db: D1Database, now: number): Promise<void>;

/**
 * Tells the owner's webhooks which bookings lost their guest, so receivers can delete their copies. Never who it was.
 */
export function queue_guest_deleted(env: Env, user_id: string, bookings: string[]): Promise<void>;

/**
 * Queues a delivery to each of the owner's webhooks that wants this event, and to those of the host who had it before.
 * Never fails what the guest or owner was doing. Whether they were queued.
 */
export function queue_hooks(env: Env, event: string, booking: string, before?: string | null): Promise<boolean>;

export function queue_workflows(env: Env, until: number): Promise<void>;

/**
 * Takes a report from another server. Keeps only what the report says, never who sent it.
 * Nothing proves an email's owner said yes: they are claims by the sending server, to be confirmed before any mail.
 */
export function receive_report(db: D1Database, sent: string, methods: string[], ip: string): Promise<void>;

export function remove_webhook(db: D1Database, user: User, id: string): Promise<void>;

export function remove_workflow(db: D1Database, user: User, id: string): Promise<void>;

/**
 * Sends the day's report. A failed send waits for the next day; withdrawals stay until one goes through.
 * With reports off, only withdrawals still go, to where reports went, so the receiver deletes those emails.
 */
export function report(db: D1Database, url: string, me: string | null | undefined, now: number): Promise<boolean>;

/**
 * A visitor's answers on their way into a booking of the event type the form sent them to: used once, within a day.
 */
export function response_for(db: D1Database, user: User, event_type_id: string, id: string): Promise<string>;

/**
 * Gives back the new one.
 */
export function roll_webhook_secret(db: D1Database, user: User, id: string): Promise<string>;

/**
 * How many messages a text is sent as, which is what the provider charges for.
 */
export function segments(text: string): number;

/**
 * An owner's yes or no to product-update emails. A no is kept as a withdrawal, so the next report tells the receiver to delete it.
 */
export function set_updates(db: D1Database, user_id: string, email: string, on: boolean): Promise<void>;

/**
 * HMAC-SHA256 of "timestamp.body", so the receiver can check it came from this server and isn't replayed late.
 */
export function sign_hook(secret: string, timestamp: number, body: string): Promise<string>;

/**
 * After a panic nothing in here can be trusted, and a request waiting on it would hang. `engine.ts` is told, so it can fail those and start again.
 */
export function start(): void;

/**
 * A visitor sends a form: their answers are kept for the owner, and they're told where to go.
 */
export function submit_form(env: Env, handle: string, slug: string, sent: any): Promise<string>;

/**
 * Where these answers would lead, for a saved form or one still being written. Stores nothing and tells nobody.
 */
export function test_form(env: Env, user: User, a: string, answers: any): Promise<string>;

/**
 * A sample for the owner's own address, never one that's passed in.
 */
export function test_workflow(env: Env, user: User, a: string): Promise<string>;

/**
 * Deletes answers of visitors who never booked from before then, some at a time.
 */
export function tidy_forms(db: D1Database, before: number): Promise<void>;

/**
 * Closes polls whose times have all passed, and deletes answers a while after a poll is over.
 */
export function tidy_polls(db: D1Database, now: number): Promise<void>;

export function tidy_team_log(db: D1Database, now: number): Promise<void>;

export function update_form(env: Env, user: User, a: string): Promise<any>;

export function update_poll(env: Env, owner: User, a: string): Promise<string>;

export function update_webhook(env: Env, user: User, id: string, a: string): Promise<string>;

export function update_workflow(env: Env, user: User, a: string): Promise<string>;

/**
 * What the poll's page shows, or null when the link is wrong. `edit` is the private part of a link that changes one answer.
 */
export function view_poll(env: Env, token: string, edit?: string | null): Promise<any>;

/**
 * For the account export: each event type over everything that's kept, under the same rules as the screen. Asked for all of them at once.
 */
export function visit_export(db: D1Database, owner_id: string, now: number): Promise<string>;

/**
 * Takes an answer, or changes one through its private link. Nothing is emailed: an address typed here isn't checked.
 */
export function vote(env: Env, token: string, a: string): Promise<string>;

/**
 * path: what comes after /api/zapier. sent: the JSON that came with it. user holds the key's id too.
 */
export function zapier(env: Env, user: User, method: string, path: string[], q: URLSearchParams, sent: string | null | undefined, tools: (name: string, args: Record<string, unknown>) => Promise<unknown>): Promise<string>;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly about_team: (a: any, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => any;
    readonly add_webhook: (a: any, b: any, c: number, d: number) => any;
    readonly add_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly all_forms: (a: any, b: any) => any;
    readonly all_polls: (a: any, b: any) => any;
    readonly check_hook_events: (a: number, b: number) => [number, number, number, number];
    readonly check_hook_url: (a: number, b: number, c: any) => [number, number, number, number];
    readonly check_workflow: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly close_poll: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly confirm_poll: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly create_form: (a: any, b: any, c: number, d: number) => any;
    readonly create_poll: (a: any, b: any, c: number, d: number) => any;
    readonly delete_form: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly fill_text: (a: number, b: number, c: any, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => [number, number, number];
    readonly find_form: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly flush_hooks: (a: any, b: number, c: number, d: number) => any;
    readonly forget_in_logs: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly form_of: (a: any, b: any, c: number, d: number) => any;
    readonly get_poll: (a: any, b: any, c: number, d: number) => any;
    readonly get_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly hook_payload: (a: any, b: number, c: number) => any;
    readonly insights: (a: any, b: number, c: number) => any;
    readonly list_forms: (a: any, b: any) => any;
    readonly list_polls: (a: any, b: any) => any;
    readonly list_responses: (a: any, b: any, c: number, d: number, e: number, f: number, g: number, h: number) => any;
    readonly list_team_log: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly list_webhooks: (a: any, b: any) => any;
    readonly list_workflows: (a: any, b: any) => any;
    readonly log_team: (a: any, b: number, c: number) => any;
    readonly mark_no_show: (a: any, b: any, c: number, d: number) => any;
    readonly out_of_calls: (a: any) => number;
    readonly prefill: (a: number, b: number, c: any) => [number, number, number];
    readonly prune_hooks: (a: any, b: number) => any;
    readonly queue_guest_deleted: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly queue_hooks: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly queue_workflows: (a: any, b: number) => any;
    readonly receive_report: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly remove_webhook: (a: any, b: any, c: number, d: number) => any;
    readonly remove_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly report: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly response_for: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly roll_webhook_secret: (a: any, b: any, c: number, d: number) => any;
    readonly segments: (a: number, b: number) => number;
    readonly set_updates: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly sign_hook: (a: number, b: number, c: number, d: number, e: number) => any;
    readonly start: () => void;
    readonly submit_form: (a: any, b: number, c: number, d: number, e: number, f: any) => any;
    readonly test_form: (a: any, b: any, c: number, d: number, e: any) => any;
    readonly test_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly tidy_forms: (a: any, b: number) => any;
    readonly tidy_polls: (a: any, b: number) => any;
    readonly tidy_team_log: (a: any, b: number) => any;
    readonly update_form: (a: any, b: any, c: number, d: number) => any;
    readonly update_poll: (a: any, b: any, c: number, d: number) => any;
    readonly update_webhook: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly update_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly view_poll: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly visit_export: (a: any, b: number, c: number, d: number) => any;
    readonly vote: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly zapier: (a: any, b: any, c: number, d: number, e: number, f: number, g: any, h: number, i: number, j: any) => any;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool__true_: (a: number, b: number, c: number, d: number) => number;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_js_sys_e93048d528382ccb___Set___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Room___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Room___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__71: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__67: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__68: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___server_79a5563a6747d0___d1__Ran__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Promise__true_: (a: number, b: number) => any;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
