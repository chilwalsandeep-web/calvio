/* tslint:disable */
/* eslint-disable */
import type { Env, User } from "../bookings/booking.ts";


export function __wbg_reset_state(): void;

/**
 * What a change is about, looked up first, as the change can delete it. null when it's not team work.
 * `kind` is what the tool changes, and `team` the team, where it's already known.
 */
export function about_team(db: D1Database, kind: string, tool: string, args: string, team: string): Promise<string>;

export function add_workflow(env: Env, user: User, a: string): Promise<string>;

export function check_workflow(env: Env, user: User, a: string, cur?: string | null): Promise<string>;

/**
 * One text to a guest with its variables filled in, and how to stop them. token: what ends their private link.
 */
export function fill_text(body: string, user: User, event: string, booking: string, site: string, token: string): string;

/**
 * Takes someone out of the logs of teams they were in, for when their account is deleted: the lines stay, but nothing in them says who it was.
 * Titles and addresses are typed by hand, so one with their name in it goes. Better one too many than their name left behind.
 * The statements to run, as they go in one batch with the rest of the account.
 */
export function forget_in_logs(db: D1Database, user: string, name: string, handles: string[]): Promise<D1PreparedStatement[]>;

export function get_workflow(db: D1Database, user: User, id: string): Promise<string>;

/**
 * Whole days in the owner's timezone, both ends included, matched on when each meeting starts. The last 30 days unless told otherwise.
 */
export function insights(db: D1Database, ask: string): Promise<string>;

/**
 * What changed in a team, newest first.
 */
export function list_team_log(db: D1Database, team: string, before: number, member?: string | null): Promise<string>;

export function list_workflows(env: Env, user: User): Promise<string>;

/**
 * Writes the change down once it's done. One that changed nothing isn't.
 */
export function log_team(db: D1Database, done: string): Promise<void>;

/**
 * Marks a guest as not having come, once. Sends the owner's no-show emails and tells their webhooks.
 */
export function mark_no_show(env: Env, user: User, id: string): Promise<number>;

export function queue_workflows(env: Env, until: number): Promise<void>;

/**
 * Takes a report from another server. Keeps only what the report says, never who sent it.
 * Nothing proves an email's owner said yes: they are claims by the sending server, to be confirmed before any mail.
 */
export function receive_report(db: D1Database, sent: string, methods: string[], ip: string): Promise<void>;

export function remove_workflow(db: D1Database, user: User, id: string): Promise<void>;

/**
 * Sends the day's report. A failed send waits for the next day; withdrawals stay until one goes through.
 * With reports off, only withdrawals still go, to where reports went, so the receiver deletes those emails.
 */
export function report(db: D1Database, url: string, me: string | null | undefined, now: number): Promise<boolean>;

/**
 * How many messages a text is sent as, which is what the provider charges for.
 */
export function segments(text: string): number;

/**
 * An owner's yes or no to product-update emails. A no is kept as a withdrawal, so the next report tells the receiver to delete it.
 */
export function set_updates(db: D1Database, user_id: string, email: string, on: boolean): Promise<void>;

/**
 * After a panic nothing in here can be trusted, and a request waiting on it would hang. `engine.ts` is told, so it can fail those and start again.
 */
export function start(): void;

/**
 * A sample for the owner's own address, never one that's passed in.
 */
export function test_workflow(env: Env, user: User, a: string): Promise<string>;

export function tidy_team_log(db: D1Database, now: number): Promise<void>;

export function update_workflow(env: Env, user: User, a: string): Promise<string>;

/**
 * For the account export: each event type over everything that's kept, under the same rules as the screen. Asked for all of them at once.
 */
export function visit_export(db: D1Database, owner_id: string, now: number): Promise<string>;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly about_team: (a: any, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => any;
    readonly add_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly check_workflow: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly fill_text: (a: number, b: number, c: any, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => [number, number, number];
    readonly forget_in_logs: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly get_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly insights: (a: any, b: number, c: number) => any;
    readonly list_team_log: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly list_workflows: (a: any, b: any) => any;
    readonly log_team: (a: any, b: number, c: number) => any;
    readonly mark_no_show: (a: any, b: any, c: number, d: number) => any;
    readonly queue_workflows: (a: any, b: number) => any;
    readonly receive_report: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly remove_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly report: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly segments: (a: number, b: number) => number;
    readonly set_updates: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly start: () => void;
    readonly test_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly tidy_team_log: (a: any, b: number) => any;
    readonly update_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly visit_export: (a: any, b: number, c: number, d: number) => any;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Room___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___JsString__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___server_79a5563a6747d0___d1__Ran__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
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
