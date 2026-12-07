/** EchoWing HTTP alert sink for serious records (`error` and above by default). */

import { compat } from "../compat.ts";
import { ConfigError, Rejected } from "../errors.ts";
import { levelLabel, levelName } from "../level.ts";
import { meta } from "../meta.ts";
import { type Queue, queue } from "../queue.ts";
import type { Entry, Sink, SlotOptions } from "../sink.ts";
import { split } from "../sink.ts";
import { seconds, showTime } from "../units.ts";

/** Options of [`EchoWing`]. */
export interface EchoWingOptions extends SlotOptions {
  url: string;
  userId?: string;
  appId?: string;
  channels?: string | readonly string[];
  to?: string | readonly string[];
  urgency?: "normal" | "urgent";
  timeout?: number | string;
  connect?: boolean;
}

/** Posts batches to EchoWing's `/api/v1/notify` HTTP endpoint; only `error` and above unless the slot sets a level or filter. */
export class EchoWing implements Sink {
  readonly kind = "echowing";
  readonly slot: SlotOptions;
  readonly #url: string;
  readonly #userId: string | undefined;
  readonly #appId: string | undefined;
  readonly #channels: readonly string[];
  readonly #to: readonly string[];
  readonly #urgency: "normal" | "urgent" | undefined;
  readonly #timeout: number;
  readonly #connect: boolean;
  readonly #min: number;

  constructor(options: EchoWingOptions) {
    const [own, slot] = split(options);
    if (own.urgency !== undefined && own.urgency !== "normal" && own.urgency !== "urgent") {
      throw new ConfigError(`echowing: \`urgency\` takes normal or urgent, not \`${own.urgency}\``);
    }
    this.slot = slot;
    this.#url = own.url;
    this.#userId = own.userId;
    this.#appId = own.appId;
    this.#channels = [own.channels ?? []].flat();
    this.#to = [own.to ?? []].flat();
    this.#urgency = own.urgency;
    this.#timeout = seconds(own.timeout ?? 10);
    this.#connect = own.connect ?? false;
    this.#min = slot.level !== undefined || slot.filter !== undefined ? 0 : 50;
  }

  enabled(level: number): boolean {
    return level >= this.#min;
  }

  /** Builds the JSON payload for EchoWing `/api/v1/notify`. */
  body(entries: readonly Entry[]): string {
    const m = meta();
    const top = Math.max(...entries.map((e) => e.record.level));
    const n = entries.length;
    const urgency = this.#urgency ?? (top >= 60 ? "urgent" : "normal");
    const metadata: Record<string, unknown> = { level: levelName(top), count: n };
    if (m.app) metadata.app = m.app;
    if (m.env) metadata.env = m.env;
    if (m.instance) metadata.instance = m.instance;
    const payload: Record<string, unknown> = {
      title: `[${m.app}] ${n} ${levelLabel(top, compat())} record${n === 1 ? "" : "s"}`,
      content: entries.map((e) => `${e.line}\n`).join(""),
      urgency,
      metadata,
    };
    if (this.#channels.length) payload.channels = [...this.#channels];
    if (this.#to.length) payload.to = [...this.#to];
    return JSON.stringify(payload);
  }

  emit(entry: Entry): Promise<void> {
    return this.emitBatch([entry]);
  }

  async emitBatch(entries: readonly Entry[]): Promise<void> {
    if (!entries.length) return;
    const m = meta();
    const r = await fetch(this.#url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-USERID": this.#userId || "serlog",
        "X-APPID": this.#appId || m.app || "serlog",
      },
      body: this.body(entries),
      signal: AbortSignal.timeout(this.#timeout * 1000),
    });
    if (r.ok) return;
    if (r.status >= 400 && r.status < 500 && r.status !== 429) throw new Rejected(`echowing answered ${r.status}`);
    throw new Error(`echowing answered ${r.status}`);
  }

  async ready(): Promise<void> {
    if (!/^https?:\/\//.test(this.#url)) throw new ConfigError(`echowing url \`${this.#url}\` is not http or https`);
    if (!this.#connect) return;
    const i = this.#url.indexOf("/api/v1/");
    const base = i >= 0 ? this.#url.slice(0, i) : this.#url.replace(/\/+$/, "");
    const r = await fetch(`${base}/health`, { signal: AbortSignal.timeout(this.#timeout * 1000) });
    if (!r.ok) throw new Error(`echowing /health answered ${r.status}`);
  }

  queued(): Queue {
    return queue(1024, { batch: 1000, wait: 60 });
  }

  options(): Record<string, unknown> {
    return {
      url: this.#url,
      ...(this.#userId && { userId: this.#userId }),
      ...(this.#appId && { appId: this.#appId }),
      ...(this.#channels.length && { channels: [...this.#channels] }),
      ...(this.#to.length && { to: [...this.#to] }),
      ...(this.#urgency && { urgency: this.#urgency }),
      ...(this.#timeout !== 10 && { timeout: showTime(this.#timeout) }),
      ...(this.#connect && { connect: true }),
    };
  }
}
