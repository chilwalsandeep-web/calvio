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

/**
 * The same from TypeScript's own objects, in JSON.
 */
export function build_mails(env: Env, kind: string, context: string, user: User, et: string, b: string): string;

/**
 * Google and Outlook invite the guest to the event themselves. A `CalDAV` event is only on the owner's calendar.
 */
export function calendar_invites(event?: string | null): boolean;

/**
 * What guests see after booking, checked.
 */
export function check_after(v: string, env: Env): string;

/**
 * The five minute job: addresses not live yet are looked at each run, live ones once a day, and one that hasn't worked for 7 days is let go.
 */
export function check_domains(env: Env, at: number): Promise<void>;

export function check_hook_events(v: string): string[];

/**
 * Public https addresses only, so a webhook can't reach this server, the account service or a private network.
 */
export function check_hook_url(v: string, env: Env): string;

/**
 * Refuses a ticked box whose number can't be right, before anything is booked.
 */
export function check_phone(phone: string): void;

export function check_workflow(env: Env, user: User, a: string, cur?: string | null): Promise<string>;

export function close_poll(db: D1Database, owner: User, id: string, confirmed: boolean): Promise<string>;

/**
 * Books one of the poll's times for the people picked, or for everyone who said yes or if needed. Each email is invited once. Unconfirmed, says who that would be.
 */
export function confirm_poll(env: Env, owner: User, a: string, confirmed: boolean): Promise<string>;

/**
 * a: JSON of what was sent.
 */
export function connect_texts(env: Env, user: User, a: string): Promise<string>;

/**
 * What the guest reads next to the box, kept with their yes.
 */
export function consent_words(user: User): string;

export function create_form(env: Env, user: User, a: string): Promise<any>;

export function create_poll(env: Env, owner: User, a: string): Promise<string>;

/**
 * Without confirm it only says what would go. Bookings made from the form keep their copy of the answers.
 */
export function delete_form(db: D1Database, user: User, id: string, confirm: boolean): Promise<string>;

/**
 * Takes one delivery event and gives the status to answer with. Anything but 2xx makes Resend try again later.
 */
export function delivery_event(env: Env, id: string, at: string, signatures: string, body: string): Promise<number>;

export function disconnect_texts(env: Env, user: User, confirm: boolean): Promise<string>;

/**
 * The owner whose pages a request on this address may show. None: the address isn't live here.
 */
export function domain_owner(env: Env, host: string): Promise<User | undefined>;

/**
 * For an entry a second guest is about to read: the first one's link stops working there.
 */
export function drop_invite_link(text: string): string;

/**
 * That line once the guest's moves are used up: only the words change, so the link stays as it was sent.
 */
export function drop_move_words(text: string, lang?: string | null): string;

export function email_on(env: Env): boolean;

/**
 * The form at a public address, or null.
 */
export function find_form(db: D1Database, handle: string, slug: string): Promise<any>;

/**
 * Sends what's due. Rows are claimed first, so two runs at once never send the same email. Gives back how many were dealt with, refused ones
 * too: the timer asks for another batch after a full one. Those held back for later don't count.
 * stands: `offerStands` from waitlist.ts, which the scheduled run passes in. Offers are left waiting without it, since they're checked right before they go.
 */
export function flush(env: Env, by: Function | null | undefined, limit: number, stands?: Function | null): Promise<number>;

/**
 * Sends what's due, six at a time, so one slow address can't hold up the rest of the batch. Rows are claimed first, so two runs never
 * send the same delivery. Gives back how many were dealt with, failed ones too: the timer asks for another batch after a full one.
 * Those put back for lack of calls don't count.
 */
export function flush_hooks(env: Env, limit: number, ids?: string[] | null): Promise<number>;

/**
 * Lines over 75 octets continue on the next line after a space, as the format asks.
 */
export function fold(line: string): string;

/**
 * For closing an account: the address goes first, so it isn't left at Cloudflare.
 */
export function forget_domain(env: Env, user_id: string): Promise<void>;

/**
 * Takes someone out of the logs of teams they were in, for when their account is deleted: the lines stay, but nothing in them says who it was.
 * Titles and addresses are typed by hand, so one with their name in it goes. Better one too many than their name left behind.
 * The statements to run, as they go in one batch with the rest of the account.
 */
export function forget_in_logs(db: D1Database, user: string, name: string, handles: string[]): Promise<D1PreparedStatement[]>;

/**
 * The key goes, and with it any text still on its way. Numbers that said stop are kept, in case the owner connects again.
 */
export function forget_texts(env: Env, user_id: string): Promise<void>;

export function form_of(db: D1Database, user: User, id: string): Promise<string>;

export function get_domain(env: Env, user: User): Promise<string>;

/**
 * One poll with everyone's answers, for its owner.
 */
export function get_poll(env: Env, owner: User, id: string): Promise<string>;

export function get_workflow(db: D1Database, user: User, id: string): Promise<string>;

/**
 * Whether delivery results come back, which freeing unconfirmed times relies on. Only Resend sends them.
 */
export function hears_back(env: Env): boolean;

export function hook_payload(env: Env, booking: string): Promise<string>;

/**
 * events: JSON of them.
 */
export function ics_file(method: string, app: string, events: string): string;

export function ics_text(s: string): string;

export function ics_time(ms: number): string;

/**
 * Whole days in the owner's timezone, both ends included, matched on when each meeting starts. The last 30 days unless told otherwise.
 */
export function insights(db: D1Database, ask: string): Promise<string>;

/**
 * The last line of a calendar invitation: the guest's own link. fixed: they can only cancel.
 */
export function invite_line(env: Env, user: User, booking: string, lang: string | null | undefined, fixed: boolean): Promise<string | undefined>;

/**
 * Keeps a guest's yes for the meetings they just booked. For a country that isn't on, nothing is kept and no text goes.
 */
export function keep_yes(env: Env, user: User, et: string, team: boolean, bookings: string[], phone: string, lang?: string | null): Promise<boolean>;

/**
 * What guests' private links are made with.
 */
export function link_key(env: Env): string | undefined;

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

export function mail_brand(user: User, origin: string): string;

/**
 * The "booked" mail once more, to the guest only and under its own key: for a join link made after they were told.
 */
export function mail_link(env: Env, ids: string[], mark: number): Promise<void>;

export function manage_token(key: string, booking: string): Promise<string>;

/**
 * Marks a guest as not having come, once. Sends the owner's no-show emails and tells their webhooks.
 */
export function mark_no_show(env: Env, user: User, id: string): Promise<number>;

/**
 * Queues the emails for something that happened, and tells the webhooks. The id makes a second call for the same thing do nothing.
 * actor: the admin who did it for the host. from: the host who had it, when another took it over.
 */
export function notify(env: Env, kind: string, booking: string, extra: string, actor?: User | null, from?: User | null): Promise<void>;

/**
 * Cloudflare stopped the run from making more calls. Nothing was tried, so it counts against nothing.
 */
export function out_of_calls(e: any): boolean;

export function polite(at: number, tz: string): boolean;

export function polite_at(at: number, tz: string): number;

/**
 * What the booking page can fill in already: name, email, phone, and any question with the same words.
 */
export function prefill(response: string, questions: Array<any>): any;

/**
 * Finished deliveries hold guests' details, so they go after a month. A page at a time, by the index the queue uses.
 */
export function prune_hooks(db: D1Database, now: number): Promise<void>;

/**
 * A full https address on the public internet that isn't this service's own. port: one of its own is fine. what: starts the messages, such as "Webhook addresses".
 */
export function public_url(v: string, env: Env, what: string, port: boolean): URL;

/**
 * Tells the owner's webhooks which bookings lost their guest, so receivers can delete their copies. Never who it was.
 */
export function queue_guest_deleted(env: Env, user_id: string, bookings: string[]): Promise<void>;

/**
 * Queues a delivery to each of the owner's webhooks that wants this event, and to those of the host who had it before.
 * Never fails what the guest or owner was doing. Whether they were queued.
 */
export function queue_hooks(env: Env, event: string, booking: string, before?: string | null): Promise<boolean>;

/**
 * Queues the emails of confirmed bookings that have none: the request died after booking, or queueing failed. Webhooks aren't sent again.
 */
export function queue_missed(env: Env, now: number): Promise<void>;

/**
 * Queues guest reminders and confirm emails that are due. Each reminder has its own id, so it goes out at most once per meeting time and move.
 */
export function queue_reminders(env: Env): Promise<void>;

export function queue_workflows(env: Env, until: number): Promise<void>;

/**
 * Takes a report from another server. Keeps only what the report says, never who sent it.
 * Nothing proves an email's owner said yes: they are claims by the sending server, to be confirmed before any mail.
 */
export function receive_report(db: D1Database, sent: string, methods: string[], ip: string): Promise<void>;

/**
 * A delivery report, or a guest's reply. false: it isn't signed with that owner's token, so it's refused.
 */
export function receive_text(env: Env, hook_key: string, url: string, body: string, signature: string): Promise<boolean>;

export function remove_domain(env: Env, user: User, confirm: boolean): Promise<string>;

export function remove_webhook(db: D1Database, user: User, id: string): Promise<void>;

export function remove_workflow(db: D1Database, user: User, id: string): Promise<void>;

/**
 * For the areas still in TypeScript. blocks and brand: JSON of them.
 */
export function render_mail(title: string, intro: string, blocks: string, footer: string, brand?: string | null): string;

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
 * Resend alone, past any cap.
 */
export function send_by_resend(env: Env, mail: string, key: string): Promise<any>;

export function send_mail(env: Env, mail: string, key: string): Promise<any>;

/**
 * Sends the text reminders that are due. The key holds the meeting time and when it was set, so each goes once per time and a move starts over.
 */
export function send_texts(env: Env, at: number): Promise<void>;

/**
 * The sender line with another name on the server's own address. Anything that could end the name early is dropped.
 */
export function sender_line(from: string, name?: string | null): string;

export function sends_as_owner(env: Env, user: User): Promise<boolean>;

/**
 * Starts an owner's own address, or asks first. Nothing is made at Cloudflare until the TXT record proves it's theirs.
 */
export function set_domain(env: Env, user: User, hostname: string, confirm: boolean): Promise<string>;

/**
 * An owner's yes or no to product-update emails. A no is kept as a withdrawal, so the next report tells the receiver to delete it.
 */
export function set_updates(db: D1Database, user_id: string, email: string, on: boolean): Promise<void>;

/**
 * HMAC-SHA256 of "timestamp.body", so the receiver can check it came from this server and isn't replayed late.
 */
export function sign_hook(secret: string, timestamp: number, body: string): Promise<string>;

export function signup(env: Env): string;

/**
 * After a panic nothing in here can be trusted, and a request waiting on it would hang. `engine.ts` is told, so it can fail those and start again.
 */
export function start(): void;

/**
 * Whether strangers can have an account here.
 */
export function strangers_join(env: Env): boolean;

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
 * team: the event type is a team's.
 */
export function text_codes(env: Env, user: User, et: string, team: boolean): Promise<string[] | undefined>;

/**
 * origin: where Twilio is told to report replies.
 */
export function text_setup(env: Env, user: User, origin: string): Promise<string>;

/**
 * Everything kept about an owner's texts, for their export. The key itself never leaves.
 */
export function texts_of(env: Env, user: User): Promise<string>;

/**
 * Deletes answers of visitors who never booked from before then, some at a time.
 */
export function tidy_forms(db: D1Database, before: number): Promise<void>;

/**
 * Closes polls whose times have all passed, and deletes answers a while after a poll is over.
 */
export function tidy_polls(db: D1Database, now: number): Promise<void>;

export function tidy_team_log(db: D1Database, now: number): Promise<void>;

/**
 * Both are queued, so nothing is owed, unless the booking has changed again since. One whose calendar change failed on the way (-2) gets its first retry.
 */
declare function told2(db: D1Database, ids: string, status: string, seq?: number | null): Promise<void>;
export { told2 as told }

export function update_form(env: Env, user: User, a: string): Promise<any>;

export function update_poll(env: Env, owner: User, a: string): Promise<string>;

export function update_texts(env: Env, user: User, a: string): Promise<string>;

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
 * For the link that takes someone off a waitlist.
 */
export function wait_token(key: string, entry: string): Promise<string>;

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
    readonly build_mails: (a: any, b: number, c: number, d: number, e: number, f: any, g: number, h: number, i: number, j: number) => [number, number, number, number];
    readonly calendar_invites: (a: number, b: number) => number;
    readonly check_after: (a: number, b: number, c: any) => [number, number, number, number];
    readonly check_domains: (a: any, b: number) => any;
    readonly check_hook_events: (a: number, b: number) => [number, number, number, number];
    readonly check_hook_url: (a: number, b: number, c: any) => [number, number, number, number];
    readonly check_phone: (a: number, b: number) => [number, number];
    readonly check_workflow: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly close_poll: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly confirm_poll: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly connect_texts: (a: any, b: any, c: number, d: number) => any;
    readonly consent_words: (a: any) => [number, number, number, number];
    readonly create_form: (a: any, b: any, c: number, d: number) => any;
    readonly create_poll: (a: any, b: any, c: number, d: number) => any;
    readonly delete_form: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly delivery_event: (a: any, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => any;
    readonly disconnect_texts: (a: any, b: any, c: number) => any;
    readonly domain_owner: (a: any, b: number, c: number) => any;
    readonly drop_invite_link: (a: number, b: number) => [number, number];
    readonly drop_move_words: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly email_on: (a: any) => number;
    readonly find_form: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly flush: (a: any, b: number, c: number, d: number) => any;
    readonly flush_hooks: (a: any, b: number, c: number, d: number) => any;
    readonly fold: (a: number, b: number) => [number, number];
    readonly forget_domain: (a: any, b: number, c: number) => any;
    readonly forget_in_logs: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly forget_texts: (a: any, b: number, c: number) => any;
    readonly form_of: (a: any, b: any, c: number, d: number) => any;
    readonly get_domain: (a: any, b: any) => any;
    readonly get_poll: (a: any, b: any, c: number, d: number) => any;
    readonly get_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly hears_back: (a: any) => number;
    readonly hook_payload: (a: any, b: number, c: number) => any;
    readonly ics_file: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly ics_text: (a: number, b: number) => [number, number];
    readonly ics_time: (a: number) => [number, number];
    readonly insights: (a: any, b: number, c: number) => any;
    readonly invite_line: (a: any, b: any, c: number, d: number, e: number, f: number, g: number) => any;
    readonly keep_yes: (a: any, b: any, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => any;
    readonly link_key: (a: any) => [number, number];
    readonly list_forms: (a: any, b: any) => any;
    readonly list_polls: (a: any, b: any) => any;
    readonly list_responses: (a: any, b: any, c: number, d: number, e: number, f: number, g: number, h: number) => any;
    readonly list_team_log: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly list_webhooks: (a: any, b: any) => any;
    readonly list_workflows: (a: any, b: any) => any;
    readonly log_team: (a: any, b: number, c: number) => any;
    readonly mail_brand: (a: any, b: number, c: number) => [number, number, number, number];
    readonly mail_link: (a: any, b: number, c: number, d: number) => any;
    readonly manage_token: (a: number, b: number, c: number, d: number) => any;
    readonly mark_no_show: (a: any, b: any, c: number, d: number) => any;
    readonly notify: (a: any, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => any;
    readonly out_of_calls: (a: any) => number;
    readonly polite: (a: number, b: number, c: number) => number;
    readonly polite_at: (a: number, b: number, c: number) => number;
    readonly prefill: (a: number, b: number, c: any) => [number, number, number];
    readonly prune_hooks: (a: any, b: number) => any;
    readonly public_url: (a: number, b: number, c: any, d: number, e: number, f: number) => [number, number, number];
    readonly queue_guest_deleted: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly queue_hooks: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly queue_missed: (a: any, b: number) => any;
    readonly queue_reminders: (a: any) => any;
    readonly queue_workflows: (a: any, b: number) => any;
    readonly receive_report: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly receive_text: (a: any, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => any;
    readonly remove_domain: (a: any, b: any, c: number) => any;
    readonly remove_webhook: (a: any, b: any, c: number, d: number) => any;
    readonly remove_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly render_mail: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => [number, number, number, number];
    readonly report: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly response_for: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly roll_webhook_secret: (a: any, b: any, c: number, d: number) => any;
    readonly segments: (a: number, b: number) => number;
    readonly send_by_resend: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly send_mail: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly send_texts: (a: any, b: number) => any;
    readonly sender_line: (a: number, b: number, c: number, d: number) => [number, number];
    readonly sends_as_owner: (a: any, b: any) => any;
    readonly set_domain: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly set_updates: (a: any, b: number, c: number, d: number, e: number, f: number) => any;
    readonly sign_hook: (a: number, b: number, c: number, d: number, e: number) => any;
    readonly signup: (a: any) => [number, number];
    readonly start: () => void;
    readonly strangers_join: (a: any) => number;
    readonly submit_form: (a: any, b: number, c: number, d: number, e: number, f: any) => any;
    readonly test_form: (a: any, b: any, c: number, d: number, e: any) => any;
    readonly test_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly text_codes: (a: any, b: any, c: number, d: number, e: number) => any;
    readonly text_setup: (a: any, b: any, c: number, d: number) => any;
    readonly texts_of: (a: any, b: any) => any;
    readonly tidy_forms: (a: any, b: number) => any;
    readonly tidy_polls: (a: any, b: number) => any;
    readonly tidy_team_log: (a: any, b: number) => any;
    readonly told: (a: any, b: number, c: number, d: number, e: number, f: number, g: number) => any;
    readonly update_form: (a: any, b: any, c: number, d: number) => any;
    readonly update_poll: (a: any, b: any, c: number, d: number) => any;
    readonly update_texts: (a: any, b: any, c: number, d: number) => any;
    readonly update_webhook: (a: any, b: any, c: number, d: number, e: number, f: number) => any;
    readonly update_workflow: (a: any, b: any, c: number, d: number) => any;
    readonly view_poll: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly visit_export: (a: any, b: number, c: number, d: number) => any;
    readonly vote: (a: any, b: number, c: number, d: number, e: number) => any;
    readonly wait_token: (a: number, b: number, c: number, d: number) => any;
    readonly zapier: (a: any, b: any, c: number, d: number, e: number, f: number, g: any, h: number, i: number, j: any) => any;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool__true_: (a: number, b: number, c: number, d: number) => number;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_js_sys_e93048d528382ccb___Set___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__122: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__118: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__119: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___server_79a5563a6747d0___d1__Ran__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__wasm_bindgen_a77100e664988d18___JsValue__true_: (a: number, b: number, c: any) => any;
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
