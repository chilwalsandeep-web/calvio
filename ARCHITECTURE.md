# Architecture

How Calvio fits together, and why. To run it, see `docs/README.md`. To change it, see `AGENTS.md` and `CONTRIBUTING.md`.

## What runs where

- **One Cloudflare Worker** (`apps/server`) serves the guest pages, the dashboard, the API and MCP. One program means one place for every rule.
- **One D1 database**, bound as `DB`, holds everything, queues included. A booking and its emails live side by side, so there is no second store to keep in step.
- **An optional R2 bucket**, bound as `PHOTOS`, holds owners' photos. Without it the app runs with photos off.
- **The dashboard** (`apps/web`) is a React app built to static files. The Worker checks sign-in before it opens the dashboard.
- **The slot engine** (`crates/slots`) is Rust compiled to `apps/server/slots/slots.wasm`. The built file is committed, so running Calvio needs no Rust.
- **The server is moving to Rust**, one area at a time, in `crates/server`, built to `apps/server/rust`. So far that's the numbers in `apps/server/insights`, the team log in `apps/server/teams`, and `telemetry`, `workflows`, `forms`, `polls`, `domains`, `hooks`, `texts` and `mail`. TypeScript checks who asks and hands over the database, and Rust reads it and answers. If Rust panics, `apps/server/rust/engine.ts` fails what waited on it and starts it again, so the rest of the server carries on.
- **The new Mac app** (`apps/mac`) is today's Mac app being rewritten in Rust, with its own screens. It isn't released yet, and builds beside today's app as "Calvio Next", so it never replaces it.
- **The desktop app** (`apps/desktop/src-tauri`) is a small Tauri window onto a server's dashboard. `apps/desktop/page` is its start screen. The menu bar panel (`panel.html`) shows the next meeting from its own look at the server every five minutes, with the window open or closed. Sign-in happens in the system browser, and the session is kept in the system keychain.
- **Two timers**, set in `wrangler.toml`. Every minute, one queues and sends reminders. Every 5 minutes, the other does all background work: email, webhooks, retries, texts, expiries, tidying up and the install report described in `docs/self-hosting.md`. Reminders have their own timer so a busy hour doesn't hold them up.

## A request's path

`fetch` in `apps/server/index.ts` handles every request.

1. It works out the server's public address, from `APP_URL` or the request.
2. If owners' own web addresses are on and the request came to one, `onOwnAddress` allows only guest routes, and only for that owner.
3. `route` refuses a body that is too large, then matches the path from top to bottom: MCP, dashboard files, sign-in, dashboard actions, connecting accounts, the guest API, then guest pages.
4. The route calls the file that owns the work. A `UserError` becomes a plain message with its status. Anything else is logged, and the visitor sees "Something went wrong".
5. Errors from the guest API are put in the guest's language on the way out.

Dashboard actions go to `/api/action`, which runs the same tools as MCP, so a person and their assistant follow the same rules. Making tokens and changing how you sign in have their own route, `/api/account`, which takes a signed-in person and never a token.

## Main files

| File | What it owns |
| --- | --- |
| `apps/server/index.ts` | Routes; the two timers are in `timers.ts` beside it |
| `apps/server/hosted.ts` | The entry for the store's hosted copy |
| `apps/server/bookings/booking.ts` | Booking, moving and cancelling; re-exports event types, hours, open times and what they share from the files beside it |
| `apps/server/slots/slots.ts` | Passes numbers to the slot engine and back |
| `apps/server/calendar/calendar.ts` | All of an owner's calendars as one, over `google.ts`, `outlook.ts` and `caldav.ts` |
| `apps/server/assistant/mcp.ts` and the `tools-*.ts` files beside it | Every tool, for assistants and the dashboard |
| `apps/server/auth/auth.ts`, `apps/server/auth/signin.ts` | Sessions and tokens, and self-hosted sign-in (`signin.ts` names what the files beside it offer) |
| `apps/server/mail/email.ts` | Booking emails, the outbox and reminders |
| `apps/server/hooks/webhooks.ts`, `apps/server/texts/texts.ts` | Signed webhooks, and text reminders |
| `apps/server/pages/page.ts` and a file a page beside it, `apps/server/pages/words.ts` | Guest pages, and the language they are in |
| `apps/server/account/account.ts`, `apps/server/account/erase.ts` | Export and delete an account, and delete one guest's details |
| `apps/server/shared/seal.ts` | Encryption of stored secrets |

## How free times are worked out

1. `openSlots` in `apps/server/bookings/open-times.ts` reads the owner's weekly hours, special dates and bookings from D1, and asks every connected calendar for its busy times, all at once.
2. If any calendar can't be read, no times are shown. Leaving one out could double-book the owner.
3. `apps/server/slots/slots.ts` hands it all to the Rust engine as plain numbers. The engine weighs hours, buffers, notice, daily limits, group places and busy times, and returns open starts in UTC.
4. The engine has no timezone data. It asks the Worker for a zone's offset at an instant, so its answers always match the platform's own timezone data.

The engine also reads CalDAV calendar text. An event it can't read exactly holds all the time it may cover.

## How a double booking is prevented

`book` first checks the time again with the same engine, calendars included. Then one SQL statement inserts the booking only if nothing overlaps it, buffers counted. The check and the write are one step, so when two guests race for a time, one gets it and the other is told it was just taken. Bookings waiting for approval hold their time too. Moving a booking, repeating bookings and polls use the same kind of guarded statement.

## Email, reminders, texts and webhooks

- **Queue first, then send.** Emails go in the `emails` table and webhooks in `webhook_deliveries`. The request sends them after it answers, and the timers pick up the rest. A mail service being down never undoes a booking.
- **Once each.** An email's id is made from what happened, the booking and, for reminders, the meeting time. Queueing it twice does nothing. A sender claims rows before sending, so two runs don't send the same one.
- **Retries wait longer each time**, then stop. The owner is told when a guest's booking email can't be sent.
- **Reminders are checked again just before they go**, and dropped if the booking was cancelled or moved.
- **Webhooks are signed** with HMAC-SHA256 over the time and the body, so a receiver can tell who sent them. Finished deliveries are deleted after a while, as they hold guests' details.
- **Texts** go through the owner's own Twilio account. Each is written down before it is sent, so a lost answer doesn't send a second. It is kept as it was sent, so a reminder that includes the manage link holds the whole link, until the guest's details are deleted or the owner's account is.

## Sign-in

- **Self-hosted** (`apps/server/index.ts`): the server keeps its own accounts. Email and password and passkeys always work. Google, GitHub, emailed links, a company login and Cloudflare Access appear once set up. A public server's first account needs the setup code, `OWNER_TOKEN`.
- **Hosted** (`apps/server/hosted.ts`): the same Worker with `ACCOUNT_URL` set, so people sign in through the store's sign-in service with OAuth and PKCE. This entry also adds the calls that service makes to the app, over private service bindings with no public route.

Either way each device gets its own session in D1.

## AI assistants

`/mcp` speaks MCP over HTTP, one message per request with no state, and takes a token the owner makes in Settings. On the hosted app, assistants can also come through the store's connector, which signs the person in and calls `McpHandler`.

Tools that book, change or remove something for someone else, replace the weekly hours, or send guests' details to a new address don't act on the first call. They return what would happen, and act only when called again with `confirm: true` after the person agrees. In the dashboard, the person's click is that yes. Some things are never open to an assistant: it can't make a token, and it only gets a dashboard link where a password or key must be typed. `docs/mcp.md` lists every tool and which ones ask first.

## Secrets

- **Server keys** are Worker secrets, or `.dev.vars` on your own machine. They are never committed.
- **Calendar and Zoom tokens, CalDAV app passwords and Twilio tokens** are sealed with AES-GCM before they reach D1. The key is `TOKEN_KEY`, a Worker secret, so a copy of the database alone doesn't open them.
- **Session tokens, agent tokens and the token in a guest's manage link** are stored only as hashes. The server only needs to recognise them, never to read them back. The one exception is a manage link sent in a text reminder, which stays in that text.
