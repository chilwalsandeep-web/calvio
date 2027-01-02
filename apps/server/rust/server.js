/* @ts-self-types="./server.d.ts" */
import { checkTimezone, userByHandle } from '../account/profile.ts';
import { PASS } from '../bookings/after.ts';
import { refuseBlocked } from '../bookings/blocked.ts';
import { bookPoll, guestSite, hashToken, ipKey, matesOf, monthStart, nameList, need, newToken, oddName, openSlots, overLimit, planRelease, siteOf, slugOf, CONFIRM_MAIL, EMAIL, TIME_MAIL, TYPE_BY_ID, typeFor, uniqueSlug } from '../bookings/booking.ts';
import { guestsSee, livePlaces, ownerCalendar } from '../calendar/calendar.ts';
import { refusal } from '../calendar/connections.ts';
import { PREFIX } from '../calendar/outlook.ts';
import { bookingNote, calendarWhere, guestDetail } from '../events/location.ts';
import { checkAnswers, checkQuestions, FORM_KINDS } from '../events/questions.ts';
import { pickOutcome, OPS } from '../events/routing.ts';
import { flushHooks, EVENTS } from '../hooks/webhooks.ts';
import { Held, told } from '../mail/email.ts';
import { dated, inLang, isLang, say, withLang } from '../pages/words.ts';
import { limitWarning, liveEventTypes, needLive, needRoom, planOf } from '../plan/plan.ts';
import { open, seal } from '../shared/seal.ts';
import { tzOffset } from '../slots/slots.ts';
import { crashed, pairs } from './engine.ts';
import * as import1 from "../pages/words.ts"
import * as import2 from "../auth/auth.ts"
import * as import3 from "../bookings/booking.ts"
import * as import4 from "../mail/email.ts"
import * as import5 from "../events/lengths.ts"
import * as import6 from "../pages/words.ts"
import * as import7 from "../pages/brand.ts"


export function __wbg_reset_state () {
    __wbg_instance_id++;
    cachedDataViewMemory0 = null;
    cachedFloat64ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    if (typeof numBytesDecoded !== 'undefined') numBytesDecoded = 0;
    if (typeof WASM_VECTOR_LEN !== 'undefined') WASM_VECTOR_LEN = 0;
    __wbg_reinit_scheduled = false;
    wasmInstance = new WebAssembly.Instance(wasmModule, __wbg_get_imports());
    wasm = wasmInstance.exports;
    wasm.__wbindgen_start();
}

/**
 * What a change is about, looked up first, as the change can delete it. null when it's not team work.
 * `kind` is what the tool changes, and `team` the team, where it's already known.
 * @param {D1Database} db
 * @param {string} kind
 * @param {string} tool
 * @param {string} args
 * @param {string} team
 * @returns {Promise<string>}
 */
export function about_team(db, kind, tool, args, team) {
    let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
    try {
        ptr0 = passStringToWasm0(kind, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(tool, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passStringToWasm0(args, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
        ptr3 = passStringToWasm0(team, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len3 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.about_team(db, ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3);
    return ret;
}

/**
 * The secret is returned only here and when it's rolled.
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<string>}
 */
export function add_webhook(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.add_webhook(env, user, ptr0, len0);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<string>}
 */
export function add_workflow(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.add_workflow(env, user, ptr0, len0);
    return ret;
}

/**
 * Every form and answer, for the owner's export.
 * @param {D1Database} db
 * @param {User} user
 * @returns {Promise<any>}
 */
export function all_forms(db, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.all_forms(db, user);
    return ret;
}

/**
 * Every poll with its times and answers, for the owner's export.
 * @param {D1Database} db
 * @param {User} owner
 * @returns {Promise<string>}
 */
export function all_polls(db, owner) {
    let ret;
    __wbg_call_guard();
    ret = wasm.all_polls(db, owner);
    return ret;
}

/**
 * The same from TypeScript's own objects, in JSON.
 * @param {Env} env
 * @param {string} kind
 * @param {string} context
 * @param {User} user
 * @param {string} et
 * @param {string} b
 * @returns {string}
 */
export function build_mails(env, kind, context, user, et, b) {
    let deferred6_0;
    let deferred6_1;
    try {
        let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
        try {
            ptr0 = passStringToWasm0(kind, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(context, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
            ptr2 = passStringToWasm0(et, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len2 = WASM_VECTOR_LEN;
            ptr3 = passStringToWasm0(b, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len3 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
            if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        let ret;
        __wbg_call_guard();
        ret = wasm.build_mails(env, ptr0, len0, ptr1, len1, user, ptr2, len2, ptr3, len3);
        var ptr5 = ret[0];
        var len5 = ret[1];
        if (ret[3]) {
            ptr5 = 0; len5 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred6_0 = ptr5;
        deferred6_1 = len5;
        return getStringFromWasm0(ptr5, len5);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred6_0, deferred6_1, 1);
    }
}

/**
 * Google and Outlook invite the guest to the event themselves. A `CalDAV` event is only on the owner's calendar.
 * @param {string | null} [event]
 * @returns {boolean}
 */
export function calendar_invites(event) {
    var ptr0 = isLikeNone(event) ? 0 : passStringToWasm0(event, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.calendar_invites(ptr0, len0);
    return ret !== 0;
}

/**
 * What guests see after booking, checked.
 * @param {string} v
 * @param {Env} env
 * @returns {string}
 */
export function check_after(v, env) {
    let deferred3_0;
    let deferred3_1;
    try {
        const ptr0 = passStringToWasm0(v, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        let ret;
        __wbg_call_guard();
        ret = wasm.check_after(ptr0, len0, env);
        var ptr2 = ret[0];
        var len2 = ret[1];
        if (ret[3]) {
            ptr2 = 0; len2 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred3_0 = ptr2;
        deferred3_1 = len2;
        return getStringFromWasm0(ptr2, len2);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

/**
 * The five minute job: addresses not live yet are looked at each run, live ones once a day, and one that hasn't worked for 7 days is let go.
 * @param {Env} env
 * @param {number} at
 * @returns {Promise<void>}
 */
export function check_domains(env, at) {
    let ret;
    __wbg_call_guard();
    ret = wasm.check_domains(env, at);
    return ret;
}

/**
 * @param {string} v
 * @returns {string[]}
 */
export function check_hook_events(v) {
    const ptr0 = passStringToWasm0(v, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.check_hook_events(ptr0, len0);
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayJsValueFromWasm0(ret[0], ret[1]);
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v2;
}

/**
 * Public https addresses only, so a webhook can't reach this server, the account service or a private network.
 * @param {string} v
 * @param {Env} env
 * @returns {string}
 */
export function check_hook_url(v, env) {
    let deferred3_0;
    let deferred3_1;
    try {
        const ptr0 = passStringToWasm0(v, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        let ret;
        __wbg_call_guard();
        ret = wasm.check_hook_url(ptr0, len0, env);
        var ptr2 = ret[0];
        var len2 = ret[1];
        if (ret[3]) {
            ptr2 = 0; len2 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred3_0 = ptr2;
        deferred3_1 = len2;
        return getStringFromWasm0(ptr2, len2);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

/**
 * Refuses a ticked box whose number can't be right, before anything is booked.
 * @param {string} phone
 */
export function check_phone(phone) {
    const ptr0 = passStringToWasm0(phone, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.check_phone(ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @param {string | null} [cur]
 * @returns {Promise<string>}
 */
export function check_workflow(env, user, a, cur) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = isLikeNone(cur) ? 0 : passStringToWasm0(cur, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.check_workflow(env, user, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {User} owner
 * @param {string} id
 * @param {boolean} confirmed
 * @returns {Promise<string>}
 */
export function close_poll(db, owner, id, confirmed) {
    const val2 = +confirmed;
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.close_poll(db, owner, ptr0, len0, val2);
    return ret;
}

/**
 * Books one of the poll's times for the people picked, or for everyone who said yes or if needed. Each email is invited once. Unconfirmed, says who that would be.
 * @param {Env} env
 * @param {User} owner
 * @param {string} a
 * @param {boolean} confirmed
 * @returns {Promise<string>}
 */
export function confirm_poll(env, owner, a, confirmed) {
    const val2 = +confirmed;
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.confirm_poll(env, owner, ptr0, len0, val2);
    return ret;
}

/**
 * a: JSON of what was sent.
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<string>}
 */
export function connect_texts(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.connect_texts(env, user, ptr0, len0);
    return ret;
}

/**
 * What the guest reads next to the box, kept with their yes.
 * @param {User} user
 * @returns {string}
 */
export function consent_words(user) {
    let deferred2_0;
    let deferred2_1;
    try {
        let ret;
        __wbg_call_guard();
        ret = wasm.consent_words(user);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<any>}
 */
export function create_form(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.create_form(env, user, ptr0, len0);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} owner
 * @param {string} a
 * @returns {Promise<string>}
 */
export function create_poll(env, owner, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.create_poll(env, owner, ptr0, len0);
    return ret;
}

/**
 * Without confirm it only says what would go. Bookings made from the form keep their copy of the answers.
 * @param {D1Database} db
 * @param {User} user
 * @param {string} id
 * @param {boolean} confirm
 * @returns {Promise<string>}
 */
export function delete_form(db, user, id, confirm) {
    const val2 = +confirm;
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.delete_form(db, user, ptr0, len0, val2);
    return ret;
}

/**
 * Takes one delivery event and gives the status to answer with. Anything but 2xx makes Resend try again later.
 * @param {Env} env
 * @param {string} id
 * @param {string} at
 * @param {string} signatures
 * @param {string} body
 * @returns {Promise<number>}
 */
export function delivery_event(env, id, at, signatures, body) {
    let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
    try {
        ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(at, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passStringToWasm0(signatures, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
        ptr3 = passStringToWasm0(body, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len3 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.delivery_event(env, ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {boolean} confirm
 * @returns {Promise<string>}
 */
export function disconnect_texts(env, user, confirm) {
    let ret;
    __wbg_call_guard();
    ret = wasm.disconnect_texts(env, user, confirm);
    return ret;
}

/**
 * The owner whose pages a request on this address may show. None: the address isn't live here.
 * @param {Env} env
 * @param {string} host
 * @returns {Promise<User | undefined>}
 */
export function domain_owner(env, host) {
    const ptr0 = passStringToWasm0(host, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.domain_owner(env, ptr0, len0);
    return ret;
}

/**
 * For an entry a second guest is about to read: the first one's link stops working there.
 * @param {string} text
 * @returns {string}
 */
export function drop_invite_link(text) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        let ret;
        __wbg_call_guard();
        ret = wasm.drop_invite_link(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * That line once the guest's moves are used up: only the words change, so the link stays as it was sent.
 * @param {string} text
 * @param {string | null} [lang]
 * @returns {string}
 */
export function drop_move_words(text, lang) {
    let deferred4_0;
    let deferred4_1;
    try {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = isLikeNone(lang) ? 0 : passStringToWasm0(lang, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        let ret;
        __wbg_call_guard();
        ret = wasm.drop_move_words(ptr0, len0, ptr1, len1);
        var ptr3 = ret[0];
        var len3 = ret[1];
        if (ret[3]) {
            ptr3 = 0; len3 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred4_0 = ptr3;
        deferred4_1 = len3;
        return getStringFromWasm0(ptr3, len3);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
    }
}

/**
 * @param {Env} env
 * @returns {boolean}
 */
export function email_on(env) {
    let ret;
    __wbg_call_guard();
    ret = wasm.email_on(env);
    return ret !== 0;
}

/**
 * The form at a public address, or null.
 * @param {D1Database} db
 * @param {string} handle
 * @param {string} slug
 * @returns {Promise<any>}
 */
export function find_form(db, handle, slug) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(handle, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(slug, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.find_form(db, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * Sends what's due. Rows are claimed first, so two runs at once never send the same email. Gives back how many were dealt with, refused ones
 * too: the timer asks for another batch after a full one. Those held back for later don't count.
 * stands: `offerStands` from waitlist.ts, which the scheduled run passes in. Offers are left waiting without it, since they're checked right before they go.
 * @param {Env} env
 * @param {Function | null | undefined} by
 * @param {number} limit
 * @param {Function | null} [stands]
 * @returns {Promise<number>}
 */
export function flush(env, by, limit, stands) {
    const val1 = +limit;
    let ret;
    __wbg_call_guard();
    ret = wasm.flush(env, isLikeNone(by) ? 0 : addToExternrefTable0(by), val1, isLikeNone(stands) ? 0 : addToExternrefTable0(stands));
    return ret;
}

/**
 * Sends what's due, six at a time, so one slow address can't hold up the rest of the batch. Rows are claimed first, so two runs never
 * send the same delivery. Gives back how many were dealt with, failed ones too: the timer asks for another batch after a full one.
 * Those put back for lack of calls don't count.
 * @param {Env} env
 * @param {number} limit
 * @param {string[] | null} [ids]
 * @returns {Promise<number>}
 */
export function flush_hooks(env, limit, ids) {
    const val2 = +limit;
    var ptr0 = isLikeNone(ids) ? 0 : passArrayJsValueToWasm0(ids, wasm.__wbindgen_malloc);
    var len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.flush_hooks(env, val2, ptr0, len0);
    return ret;
}

/**
 * Lines over 75 octets continue on the next line after a space, as the format asks.
 * @param {string} line
 * @returns {string}
 */
export function fold(line) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(line, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        let ret;
        __wbg_call_guard();
        ret = wasm.fold(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * For closing an account: the address goes first, so it isn't left at Cloudflare.
 * @param {Env} env
 * @param {string} user_id
 * @returns {Promise<void>}
 */
export function forget_domain(env, user_id) {
    const ptr0 = passStringToWasm0(user_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.forget_domain(env, ptr0, len0);
    return ret;
}

/**
 * Takes someone out of the logs of teams they were in, for when their account is deleted: the lines stay, but nothing in them says who it was.
 * Titles and addresses are typed by hand, so one with their name in it goes. Better one too many than their name left behind.
 * The statements to run, as they go in one batch with the rest of the account.
 * @param {D1Database} db
 * @param {string} user
 * @param {string} name
 * @param {string[]} handles
 * @returns {D1PreparedStatement[]}
 */
export function forget_in_logs(db, user, name, handles) {
    let ptr0, len0, ptr1, len1, ptr2, len2;
    try {
        ptr0 = passStringToWasm0(user, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passArrayJsValueToWasm0(handles, wasm.__wbindgen_malloc);
        len2 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr2) { wasm.__externref_drop_slice(ptr2, len2); wasm.__wbindgen_free(ptr2, len2 * 4, 4); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.forget_in_logs(db, ptr0, len0, ptr1, len1, ptr2, len2);
    return ret;
}

/**
 * The key goes, and with it any text still on its way. Numbers that said stop are kept, in case the owner connects again.
 * @param {Env} env
 * @param {string} user_id
 * @returns {Promise<void>}
 */
export function forget_texts(env, user_id) {
    const ptr0 = passStringToWasm0(user_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.forget_texts(env, ptr0, len0);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {User} user
 * @param {string} id
 * @returns {Promise<string>}
 */
export function form_of(db, user, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.form_of(db, user, ptr0, len0);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @returns {Promise<string>}
 */
export function get_domain(env, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.get_domain(env, user);
    return ret;
}

/**
 * One poll with everyone's answers, for its owner.
 * @param {Env} env
 * @param {User} owner
 * @param {string} id
 * @returns {Promise<string>}
 */
export function get_poll(env, owner, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.get_poll(env, owner, ptr0, len0);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {User} user
 * @param {string} id
 * @returns {Promise<string>}
 */
export function get_workflow(db, user, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.get_workflow(db, user, ptr0, len0);
    return ret;
}

/**
 * Whether delivery results come back, which freeing unconfirmed times relies on. Only Resend sends them.
 * @param {Env} env
 * @returns {boolean}
 */
export function hears_back(env) {
    let ret;
    __wbg_call_guard();
    ret = wasm.hears_back(env);
    return ret !== 0;
}

/**
 * @param {Env} env
 * @param {string} booking
 * @returns {Promise<string>}
 */
export function hook_payload(env, booking) {
    const ptr0 = passStringToWasm0(booking, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.hook_payload(env, ptr0, len0);
    return ret;
}

/**
 * events: JSON of them.
 * @param {string} method
 * @param {string} app
 * @param {string} events
 * @returns {string}
 */
export function ics_file(method, app, events) {
    let deferred5_0;
    let deferred5_1;
    try {
        let ptr0, len0, ptr1, len1, ptr2, len2;
        try {
            ptr0 = passStringToWasm0(method, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(app, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
            ptr2 = passStringToWasm0(events, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len2 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        let ret;
        __wbg_call_guard();
        ret = wasm.ics_file(ptr0, len0, ptr1, len1, ptr2, len2);
        var ptr4 = ret[0];
        var len4 = ret[1];
        if (ret[3]) {
            ptr4 = 0; len4 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred5_0 = ptr4;
        deferred5_1 = len4;
        return getStringFromWasm0(ptr4, len4);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred5_0, deferred5_1, 1);
    }
}

/**
 * @param {string} s
 * @returns {string}
 */
export function ics_text(s) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        let ret;
        __wbg_call_guard();
        ret = wasm.ics_text(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @param {number} ms
 * @returns {string}
 */
export function ics_time(ms) {
    let deferred1_0;
    let deferred1_1;
    try {
        let ret;
        __wbg_call_guard();
        ret = wasm.ics_time(ms);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * Whole days in the owner's timezone, both ends included, matched on when each meeting starts. The last 30 days unless told otherwise.
 * @param {D1Database} db
 * @param {string} ask
 * @returns {Promise<string>}
 */
export function insights(db, ask) {
    const ptr0 = passStringToWasm0(ask, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.insights(db, ptr0, len0);
    return ret;
}

/**
 * The last line of a calendar invitation: the guest's own link. fixed: they can only cancel.
 * @param {Env} env
 * @param {User} user
 * @param {string} booking
 * @param {string | null | undefined} lang
 * @param {boolean} fixed
 * @returns {Promise<string | undefined>}
 */
export function invite_line(env, user, booking, lang, fixed) {
    const val3 = +fixed;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(booking, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = isLikeNone(lang) ? 0 : passStringToWasm0(lang, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.invite_line(env, user, ptr0, len0, ptr1, len1, val3);
    return ret;
}

/**
 * Keeps a guest's yes for the meetings they just booked. For a country that isn't on, nothing is kept and no text goes.
 * @param {Env} env
 * @param {User} user
 * @param {string} et
 * @param {boolean} team
 * @param {string[]} bookings
 * @param {string} phone
 * @param {string | null} [lang]
 * @returns {Promise<boolean>}
 */
export function keep_yes(env, user, et, team, bookings, phone, lang) {
    const val5 = +team;
    let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
    try {
        ptr0 = passStringToWasm0(et, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayJsValueToWasm0(bookings, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passStringToWasm0(phone, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
        ptr3 = isLikeNone(lang) ? 0 : passStringToWasm0(lang, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len3 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__externref_drop_slice(ptr1, len1); wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.keep_yes(env, user, ptr0, len0, val5, ptr1, len1, ptr2, len2, ptr3, len3);
    return ret;
}

/**
 * What guests' private links are made with.
 * @param {Env} env
 * @returns {string | undefined}
 */
export function link_key(env) {
    let ret;
    __wbg_call_guard();
    ret = wasm.link_key(env);
    let v1;
    if (ret[0] !== 0) {
        v1 = getStringFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    }
    return v1;
}

/**
 * @param {Env} env
 * @param {User} user
 * @returns {Promise<any[]>}
 */
export function list_forms(env, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.list_forms(env, user);
    return ret;
}

/**
 * Newest first, with how many people answered.
 * @param {Env} env
 * @param {User} owner
 * @returns {Promise<string>}
 */
export function list_polls(env, owner) {
    let ret;
    __wbg_call_guard();
    ret = wasm.list_polls(env, owner);
    return ret;
}

/**
 * What visitors answered, newest first, a page at a time.
 * @param {D1Database} db
 * @param {User} user
 * @param {string} form_id
 * @param {string | null | undefined} show
 * @param {number} page
 * @param {number} skip
 * @returns {Promise<any[]>}
 */
export function list_responses(db, user, form_id, show, page, skip) {
    const val3 = +page;
    const val4 = +skip;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(form_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = isLikeNone(show) ? 0 : passStringToWasm0(show, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.list_responses(db, user, ptr0, len0, ptr1, len1, val3, val4);
    return ret;
}

/**
 * What changed in a team, newest first.
 * @param {D1Database} db
 * @param {string} team
 * @param {number} before
 * @param {string | null} [member]
 * @returns {Promise<string>}
 */
export function list_team_log(db, team, before, member) {
    const val3 = +before;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(team, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = isLikeNone(member) ? 0 : passStringToWasm0(member, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.list_team_log(db, ptr0, len0, val3, ptr1, len1);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {User} user
 * @returns {Promise<string>}
 */
export function list_webhooks(db, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.list_webhooks(db, user);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @returns {Promise<string>}
 */
export function list_workflows(env, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.list_workflows(env, user);
    return ret;
}

/**
 * Writes the change down once it's done. One that changed nothing isn't.
 * @param {D1Database} db
 * @param {string} done
 * @returns {Promise<void>}
 */
export function log_team(db, done) {
    const ptr0 = passStringToWasm0(done, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.log_team(db, ptr0, len0);
    return ret;
}

/**
 * @param {User} user
 * @param {string} origin
 * @returns {string}
 */
export function mail_brand(user, origin) {
    let deferred3_0;
    let deferred3_1;
    try {
        const ptr0 = passStringToWasm0(origin, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        let ret;
        __wbg_call_guard();
        ret = wasm.mail_brand(user, ptr0, len0);
        var ptr2 = ret[0];
        var len2 = ret[1];
        if (ret[3]) {
            ptr2 = 0; len2 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred3_0 = ptr2;
        deferred3_1 = len2;
        return getStringFromWasm0(ptr2, len2);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

/**
 * The "booked" mail once more, to the guest only and under its own key: for a join link made after they were told.
 * @param {Env} env
 * @param {string[]} ids
 * @param {number} mark
 * @returns {Promise<void>}
 */
export function mail_link(env, ids, mark) {
    const val2 = +mark;
    const ptr0 = passArrayJsValueToWasm0(ids, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.mail_link(env, ptr0, len0, val2);
    return ret;
}

/**
 * @param {string} key
 * @param {string} booking
 * @returns {Promise<string>}
 */
export function manage_token(key, booking) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(booking, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.manage_token(ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * Marks a guest as not having come, once. Sends the owner's no-show emails and tells their webhooks.
 * @param {Env} env
 * @param {User} user
 * @param {string} id
 * @returns {Promise<number>}
 */
export function mark_no_show(env, user, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.mark_no_show(env, user, ptr0, len0);
    return ret;
}

/**
 * Queues the emails for something that happened, and tells the webhooks. The id makes a second call for the same thing do nothing.
 * actor: the admin who did it for the host. from: the host who had it, when another took it over.
 * @param {Env} env
 * @param {string} kind
 * @param {string} booking
 * @param {string} extra
 * @param {User | null} [actor]
 * @param {User | null} [from]
 * @returns {Promise<void>}
 */
export function notify(env, kind, booking, extra, actor, from) {
    let ptr0, len0, ptr1, len1, ptr2, len2;
    try {
        ptr0 = passStringToWasm0(kind, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(booking, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passStringToWasm0(extra, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.notify(env, ptr0, len0, ptr1, len1, ptr2, len2, isLikeNone(actor) ? 0 : addToExternrefTable0(actor), isLikeNone(from) ? 0 : addToExternrefTable0(from));
    return ret;
}

/**
 * Cloudflare stopped the run from making more calls. Nothing was tried, so it counts against nothing.
 * @param {any} e
 * @returns {boolean}
 */
export function out_of_calls(e) {
    let ret;
    __wbg_call_guard();
    ret = wasm.out_of_calls(e);
    return ret !== 0;
}

/**
 * @param {number} at
 * @param {string} tz
 * @returns {boolean}
 */
export function polite(at, tz) {
    const val2 = +at;
    const ptr0 = passStringToWasm0(tz, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.polite(val2, ptr0, len0);
    return ret !== 0;
}

/**
 * @param {number} at
 * @param {string} tz
 * @returns {number}
 */
export function polite_at(at, tz) {
    const val2 = +at;
    const ptr0 = passStringToWasm0(tz, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.polite_at(val2, ptr0, len0);
    return ret;
}

/**
 * What the booking page can fill in already: name, email, phone, and any question with the same words.
 * @param {string} response
 * @param {Array<any>} questions
 * @returns {any}
 */
export function prefill(response, questions) {
    const ptr0 = passStringToWasm0(response, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.prefill(ptr0, len0, questions);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Finished deliveries hold guests' details, so they go after a month. A page at a time, by the index the queue uses.
 * @param {D1Database} db
 * @param {number} now
 * @returns {Promise<void>}
 */
export function prune_hooks(db, now) {
    let ret;
    __wbg_call_guard();
    ret = wasm.prune_hooks(db, now);
    return ret;
}

/**
 * A full https address on the public internet that isn't this service's own. port: one of its own is fine. what: starts the messages, such as "Webhook addresses".
 * @param {string} v
 * @param {Env} env
 * @param {string} what
 * @param {boolean} port
 * @returns {URL}
 */
export function public_url(v, env, what, port) {
    const val3 = +port;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(v, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(what, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.public_url(ptr0, len0, env, ptr1, len1, val3);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Tells the owner's webhooks which bookings lost their guest, so receivers can delete their copies. Never who it was.
 * @param {Env} env
 * @param {string} user_id
 * @param {string[]} bookings
 * @returns {Promise<void>}
 */
export function queue_guest_deleted(env, user_id, bookings) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(user_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayJsValueToWasm0(bookings, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__externref_drop_slice(ptr1, len1); wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.queue_guest_deleted(env, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * Queues a delivery to each of the owner's webhooks that wants this event, and to those of the host who had it before.
 * Never fails what the guest or owner was doing. Whether they were queued.
 * @param {Env} env
 * @param {string} event
 * @param {string} booking
 * @param {string | null} [before]
 * @returns {Promise<boolean>}
 */
export function queue_hooks(env, event, booking, before) {
    let ptr0, len0, ptr1, len1, ptr2, len2;
    try {
        ptr0 = passStringToWasm0(event, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(booking, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = isLikeNone(before) ? 0 : passStringToWasm0(before, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.queue_hooks(env, ptr0, len0, ptr1, len1, ptr2, len2);
    return ret;
}

/**
 * Queues the emails of confirmed bookings that have none: the request died after booking, or queueing failed. Webhooks aren't sent again.
 * @param {Env} env
 * @param {number} now
 * @returns {Promise<void>}
 */
export function queue_missed(env, now) {
    let ret;
    __wbg_call_guard();
    ret = wasm.queue_missed(env, now);
    return ret;
}

/**
 * Queues guest reminders and confirm emails that are due. Each reminder has its own id, so it goes out at most once per meeting time and move.
 * @param {Env} env
 * @returns {Promise<void>}
 */
export function queue_reminders(env) {
    let ret;
    __wbg_call_guard();
    ret = wasm.queue_reminders(env);
    return ret;
}

/**
 * @param {Env} env
 * @param {number} until
 * @returns {Promise<void>}
 */
export function queue_workflows(env, until) {
    let ret;
    __wbg_call_guard();
    ret = wasm.queue_workflows(env, until);
    return ret;
}

/**
 * Takes a report from another server. Keeps only what the report says, never who sent it.
 * Nothing proves an email's owner said yes: they are claims by the sending server, to be confirmed before any mail.
 * @param {D1Database} db
 * @param {string} sent
 * @param {string[]} methods
 * @param {string} ip
 * @returns {Promise<void>}
 */
export function receive_report(db, sent, methods, ip) {
    let ptr0, len0, ptr1, len1, ptr2, len2;
    try {
        ptr0 = passStringToWasm0(sent, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayJsValueToWasm0(methods, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passStringToWasm0(ip, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__externref_drop_slice(ptr1, len1); wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.receive_report(db, ptr0, len0, ptr1, len1, ptr2, len2);
    return ret;
}

/**
 * A delivery report, or a guest's reply. false: it isn't signed with that owner's token, so it's refused.
 * @param {Env} env
 * @param {string} hook_key
 * @param {string} url
 * @param {string} body
 * @param {string} signature
 * @returns {Promise<boolean>}
 */
export function receive_text(env, hook_key, url, body, signature) {
    let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
    try {
        ptr0 = passStringToWasm0(hook_key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passStringToWasm0(body, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
        ptr3 = passStringToWasm0(signature, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len3 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.receive_text(env, ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {boolean} confirm
 * @returns {Promise<string>}
 */
export function remove_domain(env, user, confirm) {
    let ret;
    __wbg_call_guard();
    ret = wasm.remove_domain(env, user, confirm);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {User} user
 * @param {string} id
 * @returns {Promise<void>}
 */
export function remove_webhook(db, user, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.remove_webhook(db, user, ptr0, len0);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {User} user
 * @param {string} id
 * @returns {Promise<void>}
 */
export function remove_workflow(db, user, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.remove_workflow(db, user, ptr0, len0);
    return ret;
}

/**
 * For the areas still in TypeScript. blocks and brand: JSON of them.
 * @param {string} title
 * @param {string} intro
 * @param {string} blocks
 * @param {string} footer
 * @param {string | null} [brand]
 * @returns {string}
 */
export function render_mail(title, intro, blocks, footer, brand) {
    let deferred7_0;
    let deferred7_1;
    try {
        let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3, ptr4, len4;
        try {
            ptr0 = passStringToWasm0(title, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(intro, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
            ptr2 = passStringToWasm0(blocks, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len2 = WASM_VECTOR_LEN;
            ptr3 = passStringToWasm0(footer, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len3 = WASM_VECTOR_LEN;
            ptr4 = isLikeNone(brand) ? 0 : passStringToWasm0(brand, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len4 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr4) { wasm.__wbindgen_free(ptr4, len4 * 1, 1); }
            if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
            if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        let ret;
        __wbg_call_guard();
        ret = wasm.render_mail(ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3, ptr4, len4);
        var ptr6 = ret[0];
        var len6 = ret[1];
        if (ret[3]) {
            ptr6 = 0; len6 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred7_0 = ptr6;
        deferred7_1 = len6;
        return getStringFromWasm0(ptr6, len6);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred7_0, deferred7_1, 1);
    }
}

/**
 * Sends the day's report. A failed send waits for the next day; withdrawals stay until one goes through.
 * With reports off, only withdrawals still go, to where reports went, so the receiver deletes those emails.
 * @param {D1Database} db
 * @param {string} url
 * @param {string | null | undefined} me
 * @param {number} now
 * @returns {Promise<boolean>}
 */
export function report(db, url, me, now) {
    const val3 = +now;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = isLikeNone(me) ? 0 : passStringToWasm0(me, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.report(db, ptr0, len0, ptr1, len1, val3);
    return ret;
}

/**
 * A visitor's answers on their way into a booking of the event type the form sent them to: used once, within a day.
 * @param {D1Database} db
 * @param {User} user
 * @param {string} event_type_id
 * @param {string} id
 * @returns {Promise<string>}
 */
export function response_for(db, user, event_type_id, id) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(event_type_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.response_for(db, user, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * Gives back the new one.
 * @param {D1Database} db
 * @param {User} user
 * @param {string} id
 * @returns {Promise<string>}
 */
export function roll_webhook_secret(db, user, id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.roll_webhook_secret(db, user, ptr0, len0);
    return ret;
}

/**
 * How many messages a text is sent as, which is what the provider charges for.
 * @param {string} text
 * @returns {number}
 */
export function segments(text) {
    const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.segments(ptr0, len0);
    return ret >>> 0;
}

/**
 * Resend alone, past any cap.
 * @param {Env} env
 * @param {string} mail
 * @param {string} key
 * @returns {Promise<any>}
 */
export function send_by_resend(env, mail, key) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(mail, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.send_by_resend(env, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * @param {Env} env
 * @param {string} mail
 * @param {string} key
 * @returns {Promise<any>}
 */
export function send_mail(env, mail, key) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(mail, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.send_mail(env, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * Sends the text reminders that are due. The key holds the meeting time and when it was set, so each goes once per time and a move starts over.
 * @param {Env} env
 * @param {number} at
 * @returns {Promise<void>}
 */
export function send_texts(env, at) {
    let ret;
    __wbg_call_guard();
    ret = wasm.send_texts(env, at);
    return ret;
}

/**
 * The sender line with another name on the server's own address. Anything that could end the name early is dropped.
 * @param {string} from
 * @param {string | null} [name]
 * @returns {string}
 */
export function sender_line(from, name) {
    let deferred3_0;
    let deferred3_1;
    try {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(from, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = isLikeNone(name) ? 0 : passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        let ret;
        __wbg_call_guard();
        ret = wasm.sender_line(ptr0, len0, ptr1, len1);
        deferred3_0 = ret[0];
        deferred3_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

/**
 * @param {Env} env
 * @param {User} user
 * @returns {Promise<boolean>}
 */
export function sends_as_owner(env, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.sends_as_owner(env, user);
    return ret;
}

/**
 * Starts an owner's own address, or asks first. Nothing is made at Cloudflare until the TXT record proves it's theirs.
 * @param {Env} env
 * @param {User} user
 * @param {string} hostname
 * @param {boolean} confirm
 * @returns {Promise<string>}
 */
export function set_domain(env, user, hostname, confirm) {
    const val2 = +confirm;
    const ptr0 = passStringToWasm0(hostname, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.set_domain(env, user, ptr0, len0, val2);
    return ret;
}

/**
 * An owner's yes or no to product-update emails. A no is kept as a withdrawal, so the next report tells the receiver to delete it.
 * @param {D1Database} db
 * @param {string} user_id
 * @param {string} email
 * @param {boolean} on
 * @returns {Promise<void>}
 */
export function set_updates(db, user_id, email, on) {
    const val3 = +on;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(user_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(email, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.set_updates(db, ptr0, len0, ptr1, len1, val3);
    return ret;
}

/**
 * HMAC-SHA256 of "timestamp.body", so the receiver can check it came from this server and isn't replayed late.
 * @param {string} secret
 * @param {number} timestamp
 * @param {string} body
 * @returns {Promise<string>}
 */
export function sign_hook(secret, timestamp, body) {
    const val3 = +timestamp;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(secret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(body, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.sign_hook(ptr0, len0, val3, ptr1, len1);
    return ret;
}

/**
 * @param {Env} env
 * @returns {string}
 */
export function signup(env) {
    let deferred1_0;
    let deferred1_1;
    try {
        let ret;
        __wbg_call_guard();
        ret = wasm.signup(env);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        __wbg_call_guard();
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * After a panic nothing in here can be trusted, and a request waiting on it would hang. `engine.ts` is told, so it can fail those and start again.
 */
export function start() {
    __wbg_call_guard();
    wasm.start();
}

/**
 * Whether strangers can have an account here.
 * @param {Env} env
 * @returns {boolean}
 */
export function strangers_join(env) {
    let ret;
    __wbg_call_guard();
    ret = wasm.strangers_join(env);
    return ret !== 0;
}

/**
 * A visitor sends a form: their answers are kept for the owner, and they're told where to go.
 * @param {Env} env
 * @param {string} handle
 * @param {string} slug
 * @param {any} sent
 * @returns {Promise<string>}
 */
export function submit_form(env, handle, slug, sent) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(handle, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(slug, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.submit_form(env, ptr0, len0, ptr1, len1, sent);
    return ret;
}

/**
 * Where these answers would lead, for a saved form or one still being written. Stores nothing and tells nobody.
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @param {any} answers
 * @returns {Promise<string>}
 */
export function test_form(env, user, a, answers) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.test_form(env, user, ptr0, len0, answers);
    return ret;
}

/**
 * A sample for the owner's own address, never one that's passed in.
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<string>}
 */
export function test_workflow(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.test_workflow(env, user, ptr0, len0);
    return ret;
}

/**
 * team: the event type is a team's.
 * @param {Env} env
 * @param {User} user
 * @param {string} et
 * @param {boolean} team
 * @returns {Promise<string[] | undefined>}
 */
export function text_codes(env, user, et, team) {
    const val2 = +team;
    const ptr0 = passStringToWasm0(et, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.text_codes(env, user, ptr0, len0, val2);
    return ret;
}

/**
 * origin: where Twilio is told to report replies.
 * @param {Env} env
 * @param {User} user
 * @param {string} origin
 * @returns {Promise<string>}
 */
export function text_setup(env, user, origin) {
    const ptr0 = passStringToWasm0(origin, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.text_setup(env, user, ptr0, len0);
    return ret;
}

/**
 * Everything kept about an owner's texts, for their export. The key itself never leaves.
 * @param {Env} env
 * @param {User} user
 * @returns {Promise<string>}
 */
export function texts_of(env, user) {
    let ret;
    __wbg_call_guard();
    ret = wasm.texts_of(env, user);
    return ret;
}

/**
 * Deletes answers of visitors who never booked from before then, some at a time.
 * @param {D1Database} db
 * @param {number} before
 * @returns {Promise<void>}
 */
export function tidy_forms(db, before) {
    let ret;
    __wbg_call_guard();
    ret = wasm.tidy_forms(db, before);
    return ret;
}

/**
 * Closes polls whose times have all passed, and deletes answers a while after a poll is over.
 * @param {D1Database} db
 * @param {number} now
 * @returns {Promise<void>}
 */
export function tidy_polls(db, now) {
    let ret;
    __wbg_call_guard();
    ret = wasm.tidy_polls(db, now);
    return ret;
}

/**
 * @param {D1Database} db
 * @param {number} now
 * @returns {Promise<void>}
 */
export function tidy_team_log(db, now) {
    let ret;
    __wbg_call_guard();
    ret = wasm.tidy_team_log(db, now);
    return ret;
}

/**
 * Both are queued, so nothing is owed, unless the booking has changed again since. One whose calendar change failed on the way (-2) gets its first retry.
 * @param {D1Database} db
 * @param {string} ids
 * @param {string} status
 * @param {number | null} [seq]
 * @returns {Promise<void>}
 */
function told2(db, ids, status, seq) {
    const val3 = +(isLikeNone(seq) ? 0 : seq);
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(ids, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(status, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.told(db, ptr0, len0, ptr1, len1, !isLikeNone(seq), val3);
    return ret;
}
export { told2 as told }

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<any>}
 */
export function update_form(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.update_form(env, user, ptr0, len0);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} owner
 * @param {string} a
 * @returns {Promise<string>}
 */
export function update_poll(env, owner, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.update_poll(env, owner, ptr0, len0);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<string>}
 */
export function update_texts(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.update_texts(env, user, ptr0, len0);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} id
 * @param {string} a
 * @returns {Promise<string>}
 */
export function update_webhook(env, user, id, a) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.update_webhook(env, user, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * @param {Env} env
 * @param {User} user
 * @param {string} a
 * @returns {Promise<string>}
 */
export function update_workflow(env, user, a) {
    const ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.update_workflow(env, user, ptr0, len0);
    return ret;
}

/**
 * What the poll's page shows, or null when the link is wrong. `edit` is the private part of a link that changes one answer.
 * @param {Env} env
 * @param {string} token
 * @param {string | null} [edit]
 * @returns {Promise<any>}
 */
export function view_poll(env, token, edit) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(token, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = isLikeNone(edit) ? 0 : passStringToWasm0(edit, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.view_poll(env, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * For the account export: each event type over everything that's kept, under the same rules as the screen. Asked for all of them at once.
 * @param {D1Database} db
 * @param {string} owner_id
 * @param {number} now
 * @returns {Promise<string>}
 */
export function visit_export(db, owner_id, now) {
    const val2 = +now;
    const ptr0 = passStringToWasm0(owner_id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.visit_export(db, ptr0, len0, val2);
    return ret;
}

/**
 * Takes an answer, or changes one through its private link. Nothing is emailed: an address typed here isn't checked.
 * @param {Env} env
 * @param {string} token
 * @param {string} a
 * @returns {Promise<string>}
 */
export function vote(env, token, a) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(token, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.vote(env, ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * For the link that takes someone off a waitlist.
 * @param {string} key
 * @param {string} entry
 * @returns {Promise<string>}
 */
export function wait_token(key, entry) {
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passStringToWasm0(key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passStringToWasm0(entry, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.wait_token(ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * path: what comes after /api/zapier. sent: the JSON that came with it. user holds the key's id too.
 * @param {Env} env
 * @param {User} user
 * @param {string} method
 * @param {string[]} path
 * @param {URLSearchParams} q
 * @param {string | null | undefined} sent
 * @param {(name: string, args: Record<string, unknown>) => Promise<unknown>} tools
 * @returns {Promise<string>}
 */
export function zapier(env, user, method, path, q, sent, tools) {
    let ptr0, len0, ptr1, len1, ptr2, len2;
    try {
        ptr0 = passStringToWasm0(method, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayJsValueToWasm0(path, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = isLikeNone(sent) ? 0 : passStringToWasm0(sent, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        len2 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
        if (ptr1) { wasm.__externref_drop_slice(ptr1, len1); wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
        throw e;
    }
    let ret;
    __wbg_call_guard();
    ret = wasm.zapier(env, user, ptr0, len0, ptr1, len1, q, ptr2, len2, tools);
    return ret;
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_DB_277e1b70df940962: function(arg0) {
            const ret = arg0.DB;
            return ret;
        },
        __wbg_Error_562e9416b3d784fb: function(arg0, arg1) {
            const ret = Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_Number_25b2d5bea20290e8: function(arg0) {
            const ret = Number(arg0);
            return ret;
        },
        __wbg_Number_de2ab425d9b8b3e8: function(arg0) {
            const ret = Number(arg0);
            return ret;
        },
        __wbg_String_dfcfe10f2cb9e157: function(arg0, arg1) {
            const ret = String(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_is_falsy_f8663756777943e1: function(arg0) {
            const ret = !arg0;
            return ret;
        },
        __wbg___wbindgen_is_function_4c000aa02c8b9599: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_null_8442f39dfd49072b: function(arg0) {
            const ret = arg0 === null;
            return ret;
        },
        __wbg___wbindgen_is_object_4d0b3e7add4a4675: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_undefined_d7900680c4b516fa: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_eq_a6eb8430514a3851: function(arg0, arg1) {
            const ret = arg0 === arg1;
            return ret;
        },
        __wbg___wbindgen_number_get_b43464d9a51bf96f: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_string_get_79aced79d7fa0b56: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_a69a1cfc42edeaa0: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg__wbg_cb_unref_9baf4a35d4541521: function(arg0) {
            arg0._wbg_cb_unref();
        },
        __wbg_account_verified_6f997127fcd00922: function(arg0) {
            const ret = arg0.account_verified;
            return ret;
        },
        __wbg_active_63f3fcc53856632f: function(arg0) {
            const ret = arg0.active;
            return ret;
        },
        __wbg_active_b6414e6de6b4a56b: function(arg0) {
            const ret = arg0.active;
            return ret;
        },
        __wbg_all_fac7ce17a7072907: function() { return handleError(function (arg0) {
            const ret = arg0.all();
            return ret;
        }, arguments); },
        __wbg_append_df73c52cd259b5ea: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.append(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
        },
        __wbg_assign_e45d628c93f5965b: function(arg0, arg1) {
            const ret = Object.assign(arg0, arg1);
            return ret;
        },
        __wbg_atob_115b305dd4827e53: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = atob(getStringFromWasm0(arg1, arg2));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_batch_9a966920acdca59d: function() { return handleError(function (arg0, arg1, arg2) {
            var v0 = getArrayJsValueFromWasm0(arg1, arg2);
            wasm.__wbindgen_free(arg1, arg2 * 4, 4);
            const ret = arg0.batch(v0);
            return ret;
        }, arguments); },
        __wbg_bind_85aae513f0a9c4ee: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.bind(...(getArrayJsValueViewFromWasm0(arg1, arg2)));
            return ret;
        }, arguments); },
        __wbg_bookPoll_f2918284902100b1: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7) {
            const ret = bookPoll(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7);
            return ret;
        }, arguments); },
        __wbg_bookingNote_2e880f505ad71342: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            const ret = bookingNote(arg1, getStringFromWasm0(arg2, arg3), getStringFromWasm0(arg4, arg5));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_brand_color_83f796771760feb8: function(arg0) {
            const ret = arg0.brand_color;
            return ret;
        },
        __wbg_btoa_189b2e909bedfe98: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = btoa(getStringFromWasm0(arg1, arg2));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_calendarWhere_fcbce9b606b4fb9a: function(arg0, arg1) {
            const ret = calendarWhere(arg1);
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_call_1ed2cbd31c4fe009: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.call(arg1, arg2, arg3);
            return ret;
        }, arguments); },
        __wbg_call_a3262fb19e5defc3: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.call(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_call_b1298bfcebe8f92c: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = arg0.call(arg1, getStringFromWasm0(arg2, arg3), arg4);
            return ret;
        }, arguments); },
        __wbg_call_d618bf8d79b824e9: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = arg0.call(arg1, arg2, arg3, arg4);
            return ret;
        }, arguments); },
        __wbg_changes_ac2588d5a59ddb79: function(arg0) {
            const ret = arg0.changes;
            return ret;
        },
        __wbg_checkAnswers_906be92de0cf017b: function() { return handleError(function (arg0, arg1) {
            const ret = checkAnswers(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_checkQuestions_110b978161f5ad5a: function() { return handleError(function (arg0, arg1) {
            const ret = checkQuestions(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_checkTimezone_52fc684081525236: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = checkTimezone(getStringFromWasm0(arg1, arg2));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_compare_fd6492245ab9b52c: function(arg0) {
            const ret = arg0.compare;
            return ret;
        },
        __wbg_crashed_cca518eceb4f4b70: function(arg0, arg1) {
            crashed(getStringFromWasm0(arg0, arg1));
        },
        __wbg_created_at_e72b88525e161ab6: function(arg0) {
            const ret = arg0.created_at;
            return ret;
        },
        __wbg_dated_1b7a36c3719f1679: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = dated(arg1, arg2);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_decodeURIComponent_87a87b17c7fcbdfb: function() { return handleError(function (arg0, arg1) {
            const ret = decodeURIComponent(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_deleteProperty_8638901ff2134d57: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.deleteProperty(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_email_b0c332947e0751b5: function(arg0, arg1) {
            const ret = arg1.email;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_error_6e96855f37ab4387: function(arg0, arg1, arg2) {
            console.error(getStringFromWasm0(arg0, arg1), arg2);
        },
        __wbg_event_type_id_fcf37ba80e75cbfd: function(arg0, arg1) {
            const ret = arg1.event_type_id;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_fallback_a76287db52a300e2: function(arg0) {
            const ret = arg0.fallback;
            return ret;
        },
        __wbg_fetch_9fb93907cae4407a: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = fetch(getStringFromWasm0(arg0, arg1), arg2);
            return ret;
        }, arguments); },
        __wbg_fields_01e9e3108ef659f0: function(arg0) {
            const ret = arg0.fields;
            return ret;
        },
        __wbg_first_b0ef436f5c92549d: function() { return handleError(function (arg0) {
            const ret = arg0.first();
            return ret;
        }, arguments); },
        __wbg_flushHooks_3a1d8481bc53d500: function(arg0, arg1, arg2, arg3) {
            var v0 = getArrayJsValueFromWasm0(arg2, arg3);
            wasm.__wbindgen_free(arg2, arg3 * 4, 4);
            const ret = flushHooks(arg0, arg1 >>> 0, v0);
            return ret;
        },
        __wbg_from_771a5ef3412aa473: function(arg0) {
            const ret = Array.from(arg0);
            return ret;
        },
        __wbg_from_pairs_53425a2189ed92f7: function(arg0) {
            const ret = new URLSearchParams(arg0);
            return ret;
        },
        __wbg_full_ca81d64e948cafa8: function(arg0) {
            const ret = arg0.full;
            return ret;
        },
        __wbg_getAll_8aac26eadb585cce: function(arg0, arg1, arg2, arg3) {
            const ret = arg1.getAll(getStringFromWasm0(arg2, arg3));
            const ptr1 = passArrayJsValueToWasm0(ret, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_getRandomValues_9856672083e37eaf: function(arg0) {
            crypto.getRandomValues(arg0);
        },
        __wbg_get_7ab37750ed249dec: function(arg0, arg1, arg2, arg3) {
            const ret = arg1.get(getStringFromWasm0(arg2, arg3));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_get_7fc740d84c515190: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_f60da4b03334108f: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_unchecked_d336d9096ad9175f: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_guestDetail_14077a3592939588: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = guestDetail(arg1, getStringFromWasm0(arg2, arg3));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_guestSite_a64b98e37d10f5d4: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = guestSite(arg0, getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
            return ret;
        }, arguments); },
        __wbg_guestsSee_358bcac6a1ca4487: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = guestsSee(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_handle_1352feea67b04f1c: function(arg0, arg1) {
            const ret = arg1.handle;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_has_a0d8796fa214cc69: function(arg0, arg1) {
            const ret = arg0.has(arg1);
            return ret;
        },
        __wbg_hashToken_176482a4827cf2aa: function() { return handleError(function (arg0, arg1) {
            const ret = hashToken(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_hide_app_name_37a4f231ddd018ae: function(arg0) {
            const ret = arg0.hide_app_name;
            return ret;
        },
        __wbg_hide_guests_332a468f39bf34a8: function(arg0) {
            const ret = arg0.hide_guests;
            return ret;
        },
        __wbg_host_c854defe66336191: function(arg0, arg1) {
            const ret = arg1.host;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_hostname_58eb89800d982d23: function(arg0, arg1) {
            const ret = arg1.hostname;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_href_bc9a183808232205: function(arg0, arg1) {
            const ret = arg1.href;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_id_3fae92cdb5157c7e: function(arg0, arg1) {
            const ret = arg1.id;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_id_798d2cad040c8bf5: function(arg0, arg1) {
            const ret = arg1.id;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_id_b0d6f077fce4eafe: function(arg0) {
            const ret = arg0.id;
            return ret;
        },
        __wbg_importKey_24d587578cc607d2: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            const ret = crypto.subtle.importKey(getStringFromWasm0(arg0, arg1), arg2, arg3, arg4 !== 0, arg5);
            return ret;
        }, arguments); },
        __wbg_inLang_5491191002b8149c: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            try {
                var state0 = {a: arg2, b: arg3};
                var cb0 = () => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_a77100e664988d18___convert__closures_____invoke_______true_(a, state0.b, );
                    } finally {
                        state0.a = a;
                    }
                };
                inLang(arg0 === 0 ? undefined : getStringFromWasm0(arg0, arg1), cb0);
            } finally {
                state0.a = 0;
            }
        }, arguments); },
        __wbg_instanceof_Held_daa3e6d62dc90bea: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Held;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_ipKey_dd6bbd600f6ac716: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = ipKey(arg0, getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_isLang_82087174d3d52ae1: function(arg0, arg1) {
            const ret = isLang(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_json_1228d52964374ef0: function() { return handleError(function (arg0) {
            const ret = arg0.json();
            return ret;
        }, arguments); },
        __wbg_keys_204cda45a904e4b9: function(arg0) {
            const ret = arg0.keys();
            return ret;
        },
        __wbg_kind_965ff41299179c65: function(arg0, arg1) {
            const ret = arg1.kind;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_lang_c1e40d81be68e370: function(arg0, arg1) {
            const ret = arg1.lang;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_length_b759258cbcb7eee4: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_f910e4387e9c59ad: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_limitWarning_2aef51cdf70924b1: function() { return handleError(function (arg0, arg1) {
            const ret = limitWarning(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_liveEventTypes_76a41af564752161: function() { return handleError(function (arg0, arg1) {
            const ret = liveEventTypes(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_livePlaces_0648b38c4750c490: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = livePlaces(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_location_e7054a650a9aec8b: function(arg0) {
            const ret = arg0.location;
            return ret;
        },
        __wbg_logo_key_bb7f5780a056010c: function(arg0, arg1) {
            const ret = arg1.logo_key;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_matesOf_d15f9c690a24c130: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = matesOf(arg0, getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_max_3a4cde254473a3f6: function(arg0) {
            const ret = arg0.max;
            return ret;
        },
        __wbg_message_a3de8488bca5ba21: function(arg0, arg1) {
            const ret = arg1.message;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_meta_4c5cc910020fb01a: function(arg0) {
            const ret = arg0.meta;
            return ret;
        },
        __wbg_minutes_41bddfab5d8a1bef: function(arg0) {
            const ret = arg0.minutes;
            return ret;
        },
        __wbg_monthStart_c574cf80e49053c6: function() { return handleError(function (arg0, arg1) {
            const ret = monthStart(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_nameList_deddfd19ce3806fb: function(arg0, arg1, arg2) {
            var v0 = getArrayJsValueFromWasm0(arg1, arg2);
            wasm.__wbindgen_free(arg1, arg2 * 4, 4);
            const ret = nameList(v0);
            const ptr2 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len2 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len2, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr2, true);
        },
        __wbg_name_d26f3e333a76f3fb: function(arg0, arg1) {
            const ret = arg1.name;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_needLive_86cb7271f9a87d0d: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = needLive(arg0, arg1, getStringFromWasm0(arg2, arg3));
            return ret;
        }, arguments); },
        __wbg_needRoom_2db2b42c60f480d5: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = needRoom(arg0, arg1, getStringFromWasm0(arg2, arg3));
            return ret;
        }, arguments); },
        __wbg_need_5069355f9273ee9f: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            need(arg0 !== 0, getStringFromWasm0(arg1, arg2), arg3);
        }, arguments); },
        __wbg_newToken_9c048a566e4243c2: function(arg0) {
            const ret = newToken();
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_new_12418175a4e88b0d: function(arg0, arg1) {
            const ret = new Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_267aaeaba2d514d1: function(arg0, arg1, arg2) {
            const ret = new Held(getStringFromWasm0(arg0, arg1), arg2);
            return ret;
        },
        __wbg_new_47440762304a86e7: function(arg0) {
            const ret = new Uint8Array(arg0);
            return ret;
        },
        __wbg_new_57d16e37d8b40558: function(arg0, arg1, arg2, arg3) {
            const ret = new RegExp(getStringFromWasm0(arg0, arg1), getStringFromWasm0(arg2, arg3));
            return ret;
        },
        __wbg_new_6c8302ee24a11b7b: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_6d8af4160b4ad20e: function() { return handleError(function (arg0, arg1) {
            const ret = new URL(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_new_94c9c83de1ef96ca: function(arg0, arg1) {
            const ret = new URLSearchParams(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_b847e1069cedd6d6: function(arg0, arg1) {
            const ret = new Intl.Collator(arg0, arg1);
            return ret;
        },
        __wbg_new_cb000cdc2eebffcc: function(arg0) {
            const ret = new Date(arg0);
            return ret;
        },
        __wbg_new_faf1c9a2329cf89c: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_from_slice_b5529499a248b8b0: function(arg0, arg1) {
            const ret = new Uint8Array(getArrayU8FromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_typed_f67d2741c99cb848: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_with_length_86004102e0edb254: function(arg0) {
            const ret = new Uint8Array(arg0 >>> 0);
            return ret;
        },
        __wbg_normalize_4f176c1a6abd5ef6: function(arg0, arg1, arg2) {
            const ret = arg0.normalize(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_now_6ee7c0d30965adb1: function() {
            const ret = Date.now();
            return ret;
        },
        __wbg_oddName_ed0a0942de79ea83: function(arg0, arg1) {
            const ret = oddName(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_of_298433cef350a21f: function(arg0) {
            const ret = Array.of(arg0);
            return ret;
        },
        __wbg_of_41ee8331c9d96c81: function(arg0, arg1) {
            const ret = Array.of(arg0, arg1);
            return ret;
        },
        __wbg_ok_65244eddfc3be237: function(arg0) {
            const ret = arg0.ok;
            return ret;
        },
        __wbg_openSlots_951827251b23b2d0: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            const ret = openSlots(arg0, arg1, arg2, arg3, arg4, arg5);
            return ret;
        }, arguments); },
        __wbg_open_73d85de32781f13f: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = open(arg0, getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_origin_5ed54db8c2683a8e: function(arg0, arg1) {
            const ret = arg1.origin;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_origin_77424268f3ec74bd: function(arg0, arg1) {
            const ret = arg1.origin;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_overLimit_9aae55b43cdbac09: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = overLimit(arg0, getStringFromWasm0(arg1, arg2), arg3 >>> 0, arg4 >>> 0);
            return ret;
        }, arguments); },
        __wbg_own_address_197355586dc7bc78: function(arg0) {
            const ret = arg0.own_address;
            return ret;
        },
        __wbg_ownerCalendar_fb6f1eab2ad5a89e: function() { return handleError(function (arg0) {
            const ret = ownerCalendar(arg0);
            return ret;
        }, arguments); },
        __wbg_pairs_948ae95d856e1e66: function(arg0, arg1) {
            const ret = pairs(arg1);
            const ptr1 = passArrayF64ToWasm0(ret, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_parse_799ec5175b999c2a: function(arg0, arg1) {
            const ret = Date.parse(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_parse_bec202ef049d30e3: function() { return handleError(function (arg0, arg1) {
            const ret = JSON.parse(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_parse_dfbecc4de482109b: function() { return handleError(function (arg0) {
            const ret = JSON.parse(arg0);
            return ret;
        }, arguments); },
        __wbg_password_48624cb3ac634bc8: function(arg0, arg1) {
            const ret = arg1.password;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_pickOutcome_56f3c1da8ed22fa5: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            try {
                var state0 = {a: arg4, b: arg5};
                var cb0 = (arg0) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_a77100e664988d18___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool__true_(a, state0.b, arg0);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = pickOutcome(arg0, arg1, arg2, arg3, cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        }, arguments); },
        __wbg_planOf_a10dce0a5866a60a: function() { return handleError(function (arg0, arg1) {
            const ret = planOf(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_planRelease_cde88baa0711885a: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = planRelease(arg0, getStringFromWasm0(arg1, arg2), arg3);
            return ret;
        }, arguments); },
        __wbg_port_dd231fc93554d6e6: function(arg0, arg1) {
            const ret = arg1.port;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_prepare_fb8d842d85438d3d: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.prepare(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_protocol_431a7559d3aa6af3: function(arg0, arg1) {
            const ret = arg1.protocol;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_prototypesetcall_bbd428f999d16198: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_push_21a3ecbc3ed077b5: function(arg0, arg1) {
            const ret = arg0.push(arg1);
            return ret;
        },
        __wbg_questions_d1d6fabe7e4d215c: function(arg0) {
            const ret = arg0.questions;
            return ret;
        },
        __wbg_queueMicrotask_843aafe15bfde377: function(arg0) {
            queueMicrotask(arg0);
        },
        __wbg_queueMicrotask_ecc9d783687d74a2: function(arg0) {
            const ret = arg0.queueMicrotask;
            return ret;
        },
        __wbg_randomUUID_9d07ec3155ccfdde: function(arg0) {
            const ret = crypto.randomUUID();
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_refusal_74c557cb5d6418b1: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = refusal(getStringFromWasm0(arg0, arg1), arg2, arg3);
            return ret;
        }, arguments); },
        __wbg_refuseBlocked_6370bf1bcbd87a68: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            var v0 = getArrayJsValueFromWasm0(arg1, arg2);
            wasm.__wbindgen_free(arg1, arg2 * 4, 4);
            const ret = refuseBlocked(arg0, v0, getStringFromWasm0(arg3, arg4), getStringFromWasm0(arg5, arg6));
            return ret;
        }, arguments); },
        __wbg_reject_4d05f0f5a3f3f8cd: function(arg0) {
            const ret = Promise.reject(arg0);
            return ret;
        },
        __wbg_replace_1d9658b5b01fb756: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.replace(arg1, getStringFromWasm0(arg2, arg3));
            return ret;
        },
        __wbg_resolve_7beb272f3dce1fba: function(arg0) {
            const ret = Promise.resolve(arg0);
            return ret;
        },
        __wbg_results_c81982e50ac9c40b: function(arg0) {
            const ret = arg0.results;
            return ret;
        },
        __wbg_rules_a74ecab617124bfb: function(arg0) {
            const ret = arg0.rules;
            return ret;
        },
        __wbg_run_f20bf94fcead4279: function() { return handleError(function (arg0) {
            const ret = arg0.run();
            return ret;
        }, arguments); },
        __wbg_say_05b347ce654bd91b: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = say(getStringFromWasm0(arg1, arg2), arg3);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_seal_e7ef16cd31ae7261: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = seal(arg0, getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_search_7be0575ba25eea3c: function(arg0, arg1) {
            const ret = arg1.search;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_send_3b60809b3c3abf34: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.send(arg1);
            return ret;
        }, arguments); },
        __wbg_set_3912bdb7f7ef34c4: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_search_0812b7b1c6ba695a: function(arg0, arg1, arg2) {
            arg0.search = getStringFromWasm0(arg1, arg2);
        },
        __wbg_sign_99aefcedd288fe59: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = crypto.subtle.sign(getStringFromWasm0(arg0, arg1), arg2, arg3);
            return ret;
        }, arguments); },
        __wbg_siteOf_2cbc0500389e4189: function(arg0, arg1) {
            const ret = siteOf(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_size_a7f42bd729867f07: function(arg0) {
            const ret = arg0.size;
            return ret;
        },
        __wbg_slice_2f01cbeec5a827e9: function(arg0, arg1) {
            const ret = arg1.slice();
            const ptr1 = passArrayJsValueToWasm0(ret, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_slice_8a8a4cf7ced8298a: function(arg0, arg1, arg2) {
            const ret = arg0.slice(arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_slots_a9c66f888bd7bf1b: function(arg0, arg1) {
            const ret = arg1.slots;
            const ptr1 = passArrayF64ToWasm0(ret, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_slugOf_839a52872cf7be9e: function(arg0, arg1, arg2) {
            const ret = slugOf(getStringFromWasm0(arg1, arg2));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_slug_518472d9c4a85590: function(arg0, arg1) {
            const ret = arg1.slug;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_slug_8865a71cdd4d247b: function(arg0, arg1) {
            const ret = arg1.slug;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_static_accessor_CONFIRM_MAIL_7570ac32d7c59307: function() {
            const ret = CONFIRM_MAIL;
            return ret;
        },
        __wbg_static_accessor_EMAIL_1da3c5a8eed33cdd: function() {
            const ret = EMAIL;
            return ret;
        },
        __wbg_static_accessor_EVENTS_2a9d6feff7f5ce69: function() {
            const ret = EVENTS;
            return ret;
        },
        __wbg_static_accessor_FORM_KINDS_b17fc1eda5568b57: function() {
            const ret = FORM_KINDS;
            return ret;
        },
        __wbg_static_accessor_GLOBAL_5b59c807dad946c8: function() {
            const ret = typeof global === 'undefined' ? undefined : global;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_GLOBAL_THIS_50347cf7bb427660: function() {
            const ret = typeof globalThis === 'undefined' ? undefined : globalThis;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_OPS_8e5dfff42be925a5: function() {
            const ret = OPS;
            return ret;
        },
        __wbg_static_accessor_OUTLOOK_c60102227f454314: function() {
            const ret = PREFIX;
            return ret;
        },
        __wbg_static_accessor_PASS_0cafefd9533134ec: function() {
            const ret = PASS;
            return ret;
        },
        __wbg_static_accessor_SELF_88fdba72e177fcf4: function() {
            const ret = typeof self === 'undefined' ? undefined : self;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_TIME_MAIL_6ced66f71612fdb5: function() {
            const ret = TIME_MAIL;
            return ret;
        },
        __wbg_static_accessor_TYPE_BY_ID_de1805c53c473781: function() {
            const ret = TYPE_BY_ID;
            return ret;
        },
        __wbg_static_accessor_WINDOW_7cd050778d82f47e: function() {
            const ret = typeof window === 'undefined' ? undefined : window;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_status_66be9a0a548b9f4d: function(arg0) {
            const ret = arg0.status;
            return ret;
        },
        __wbg_stringify_ccda0a9728d9522a: function() { return handleError(function (arg0) {
            const ret = JSON.stringify(arg0);
            return ret;
        }, arguments); },
        __wbg_team_id_33def76f588f0aa7: function(arg0) {
            const ret = arg0.team_id;
            return ret;
        },
        __wbg_test_3364a6f591d4c784: function(arg0, arg1, arg2) {
            const ret = arg0.test(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_texts_4ec26c6c23c8bc44: function(arg0) {
            const ret = arg0.texts;
            return ret;
        },
        __wbg_then_50c4cf7c4d3bbb80: function(arg0, arg1, arg2) {
            const ret = arg0.then(arg1, arg2);
            return ret;
        },
        __wbg_then_6209579a4579bd43: function(arg0) {
            const ret = arg0.then;
            return ret;
        },
        __wbg_then_e2c8d38f1d0ac48e: function(arg0, arg1) {
            const ret = arg0.then(arg1);
            return ret;
        },
        __wbg_timeout_426ab41a7d66f90e: function(arg0) {
            const ret = AbortSignal.timeout(arg0 >>> 0);
            return ret;
        },
        __wbg_timezone_82b879924f0af968: function(arg0, arg1) {
            const ret = arg1.timezone;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_title_8b147c997c7f5e46: function(arg0, arg1) {
            const ret = arg1.title;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_title_a3cc5d3c0f6057b3: function(arg0) {
            const ret = arg0.title;
            return ret;
        },
        __wbg_toISOString_dfa2fd6a21d2de64: function(arg0) {
            const ret = arg0.toISOString();
            return ret;
        },
        __wbg_toLowerCase_5f230b88cf47772a: function(arg0) {
            const ret = arg0.toLowerCase();
            return ret;
        },
        __wbg_told_d5697e8438a15b1a: function(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            var v0 = getArrayJsValueFromWasm0(arg1, arg2);
            wasm.__wbindgen_free(arg1, arg2 * 4, 4);
            const ret = told(arg0, v0, getStringFromWasm0(arg3, arg4), arg5 === 0 ? undefined : arg6);
            return ret;
        },
        __wbg_typeFor_df2e0ba395a2cfdb: function() { return handleError(function (arg0, arg1) {
            const ret = typeFor(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_tzOffset_796afe4a667e146b: function() { return handleError(function (arg0, arg1) {
            const ret = tzOffset(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_uniqueSlug_76df8f5651b4647c: function() { return handleError(function (arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = () => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Promise__true_(a, state0.b, );
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = uniqueSlug(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        }, arguments); },
        __wbg_until_3f2f5b3ca39d1a86: function(arg0) {
            const ret = arg0.until;
            return ret;
        },
        __wbg_upgrade_url_18c56a377582eff3: function(arg0) {
            const ret = arg0.upgrade_url;
            return ret;
        },
        __wbg_userByHandle_30bc44a342736c59: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = userByHandle(arg0, getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_user_id_caeeb6a53ab86cd1: function(arg0, arg1) {
            const ret = arg1.user_id;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_username_36b3374c0fea9d8b: function(arg0, arg1) {
            const ret = arg1.username;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_verify_7133df3ec43ed387: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = crypto.subtle.verify(getStringFromWasm0(arg0, arg1), arg2, arg3, arg4);
            return ret;
        }, arguments); },
        __wbg_waitUntil_be1fd99704ce0e71: function(arg0) {
            const ret = arg0.waitUntil;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_withLang_2d6974a585d358ad: function(arg0, arg1, arg2) {
            const ret = withLang(getStringFromWasm0(arg1, arg2));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbindgen_generic_0000000000000001: function(arg0) {
            // Cast intrinsic for `Boolean -> Externref`.
            const ret = arg0 !== 0;
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 20, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___server_79a5563a6747d0___d1__Ran__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_);
            return ret;
        },
        __wbindgen_generic_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 640, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_);
            return ret;
        },
        __wbindgen_generic_0000000000000004: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 8, ret: Externref, inner_ret: Some(Externref) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__wasm_bindgen_a77100e664988d18___JsValue__true_);
            return ret;
        },
        __wbindgen_generic_0000000000000005: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Array<any>")], shim_idx: 16, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_);
            return ret;
        },
        __wbindgen_generic_0000000000000006: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("ArrayBuffer")], shim_idx: 16, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__118);
            return ret;
        },
        __wbindgen_generic_0000000000000007: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("string")], shim_idx: 16, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__119);
            return ret;
        },
        __wbindgen_generic_0000000000000008: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Option(Externref)], shim_idx: 10, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_);
            return ret;
        },
        __wbindgen_generic_0000000000000009: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Option(NamedExternref("Set<any>"))], shim_idx: 13, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_js_sys_e93048d528382ccb___Set___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_);
            return ret;
        },
        __wbindgen_generic_000000000000000a: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Option(NamedExternref("User"))], shim_idx: 10, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__122);
            return ret;
        },
        __wbindgen_generic_000000000000000b: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_000000000000000c: function(arg0) {
            // Cast intrinsic for `I32 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_000000000000000d: function(arg0) {
            // Cast intrinsic for `Option(NamedExternref("User")) -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_000000000000000e: function(arg0, arg1) {
            let v0;
            if (arg0 !== 0) {
                v0 = getStringFromWasm0(arg0, arg1);
                wasm.__wbindgen_free(arg0, arg1 * 1, 1);
            }
            // Cast intrinsic for `Option(String) -> Externref`.
            const ret = v0;
            return ret;
        },
        __wbindgen_generic_000000000000000f: function(arg0, arg1) {
            let v0;
            if (arg0 !== 0) {
                v0 = getArrayJsValueFromWasm0(arg0, arg1);
                wasm.__wbindgen_free(arg0, arg1 * 4, 4);
            }
            // Cast intrinsic for `Option(Vector(NamedExternref("string"))) -> Externref`.
            const ret = v0;
            return ret;
        },
        __wbindgen_generic_0000000000000010: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000011: function(arg0, arg1) {
            let deferred0_0;
            let deferred0_1;
            try {
                deferred0_0 = arg0;
                deferred0_1 = arg1;
                // Cast intrinsic for `String -> Externref`.
                const ret = getStringFromWasm0(arg0, arg1);
                return ret;
            } finally {
                __wbg_call_guard();
                wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
            }
        },
        __wbindgen_generic_0000000000000012: function(arg0) {
            // Cast intrinsic for `U16 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000013: function(arg0) {
            // Cast intrinsic for `U32 -> Externref`.
            const ret = arg0 >>> 0;
            return ret;
        },
        __wbindgen_generic_0000000000000014: function(arg0, arg1) {
            var v0 = getArrayJsValueFromWasm0(arg0, arg1);
            wasm.__wbindgen_free(arg0, arg1 * 4, 4);
            // Cast intrinsic for `Vector(Externref) -> Externref`.
            const ret = v0;
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./server_bg.js": import0,
        "../pages/words.ts": import1,
        "../auth/auth.ts": import2,
        "../bookings/booking.ts": import3,
        "../mail/email.ts": import4,
        "../events/lengths.ts": import5,
        "../pages/words.ts": import6,
        "../pages/brand.ts": import7,
    };
}

function __wbg_call_guard() {
    if (__wbg_reinit_scheduled) {
        __wbg_reset_state();
        return;
    }
}
function wasm_bindgen_a77100e664988d18___convert__closures_____invoke_______true_(arg0, arg1) {
    __wbg_call_guard();
    wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke_______true_(arg0, arg1);
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Promise__true_(arg0, arg1) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Promise__true_(arg0, arg1);
    return ret;
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__wasm_bindgen_a77100e664988d18___JsValue__true_(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__wasm_bindgen_a77100e664988d18___JsValue__true_(arg0, arg1, arg2);
    return ret;
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___server_79a5563a6747d0___d1__Ran__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___server_79a5563a6747d0___d1__Ran__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___wasm_bindgen_a77100e664988d18___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__118(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__118(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__119(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___ArrayBuffer__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__119(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {
    __wbg_call_guard();
    wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined___js_sys_e93048d528382ccb___Function_fn_wasm_bindgen_a77100e664988d18___JsValue_____wasm_bindgen_a77100e664988d18___sys__Undefined_______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, isLikeNone(arg2) ? 0 : addToExternrefTable0(arg2));
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_js_sys_e93048d528382ccb___Set___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_js_sys_e93048d528382ccb___Set___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true_(arg0, arg1, isLikeNone(arg2) ? 0 : addToExternrefTable0(arg2));
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__122(arg0, arg1, arg2) {
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___core_6a51abefd5362b2___option__Option_server_79a5563a6747d0___Plan___core_6a51abefd5362b2___result__Result_____wasm_bindgen_a77100e664988d18___JsError___true__122(arg0, arg1, isLikeNone(arg2) ? 0 : addToExternrefTable0(arg2));
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_a77100e664988d18___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool__true_(arg0, arg1, arg2) {
    const ptr0 = passStringToWasm0(arg2, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    let ret;
    __wbg_call_guard();
    ret = wasm.wasm_bindgen_a77100e664988d18___convert__closures_____invoke___alloc_e55a19737d9c830c___string__String__bool__true_(arg0, arg1, ptr0, len0);
    return ret !== 0;
}


let __wbg_instance_id = 0;

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => {
    if (state.instance === __wbg_instance_id) {
        wasm.__wbindgen_destroy_closure(state.a, state.b);
    }
});

function getArrayJsValueFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    wasm.__externref_drop_slice(ptr, len);
    return result;
}

function getArrayJsValueViewFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    return result;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    if (len <= 12) {
        const mem = getUint8ArrayMemory0();
        const end = ptr + len;
        let str = '';
        let i = ptr;
        for (; i + 4 <= end; i += 4) {
            const a = mem[i], b = mem[i + 1], c = mem[i + 2], d = mem[i + 3];
            if ((a | b | c | d) > 0x7F) break;
            str += String.fromCharCode(a, b, c, d);
        }
        for (; i < end; i++) {
            if (mem[i] > 0x7F) break;
            str += String.fromCharCode(mem[i]);
        }
        if (i === end) return str;
    }
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
        return null;
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function makeClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1, instance: __wbg_instance_id };
    const real = (...args) => {

        if (state.instance !== __wbg_instance_id) {
            throw new Error('Cannot invoke closure from previous WASM instance');
        }

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        try {
            return f(state.a, state.b, ...args);
        } finally {
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1, instance: __wbg_instance_id };
    const real = (...args) => {

        if (state.instance !== __wbg_instance_id) {
            throw new Error('Cannot invoke closure from previous WASM instance');
        }

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passArrayF64ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 8, 8) >>> 0;
    getFloat64ArrayMemory0().set(arg, ptr / 8);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passArrayJsValueToWasm0(array, malloc) {
    const ptr = malloc(array.length * 4, 4) >>> 0;
    for (let i = 0; i < array.length; i++) {
        const add = addToExternrefTable0(array[i]);
        getDataViewMemory0().setUint32(ptr + 4 * i, add, true);
    }
    WASM_VECTOR_LEN = array.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

let __wbg_reinit_scheduled = false;

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedFloat64ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('server_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
