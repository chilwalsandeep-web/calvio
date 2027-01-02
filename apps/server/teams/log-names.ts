// Kept apart from team-log.ts, which needs every tool: deleting an account is one of them.
import type { Env, User } from "../bookings/booking.ts";
import { run } from "../rust/engine.ts";

/** What takes someone out of the logs of teams they were in, for when their account is deleted. */
export const forgetInLogs = (env: Env, user: User, handles: string[]) => run((rust) => rust.forget_in_logs(env.DB, user.id, user.name, handles));
