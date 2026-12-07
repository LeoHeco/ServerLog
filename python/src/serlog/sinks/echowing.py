"""EchoWing HTTP alert sink for serious records (`error` and above by default)."""

import json
import urllib.error
import urllib.request
from collections.abc import Sequence
from typing import Unpack, override

from ..compat import compat
from ..errors import ConfigError, Rejected
from ..level import Level
from ..meta import meta
from ..queues import Queue
from ..sink import Entry, Sink, SlotKeys
from ..units import seconds
from ..units import show as show_time


class EchoWing(Sink):
    """Posts batches to EchoWing's `/api/v1/notify` HTTP endpoint; only `error` and above unless the slot sets a level or filter."""

    kind = "echowing"

    def __init__(
        self,
        url: str,
        *,
        user_id: str | None = None,
        app_id: str | None = None,
        channels: str | Sequence[str] = (),
        to: str | Sequence[str] = (),
        urgency: str | None = None,
        timeout: float | str = 10,
        connect: bool = False,
        **slot: Unpack[SlotKeys],
    ) -> None:
        super().__init__(**slot)
        if urgency is not None and urgency not in ("normal", "urgent"):
            raise ConfigError(f"echowing: `urgency` takes normal or urgent, not {urgency!r}")
        self.__url = url
        self.__user_id = user_id
        self.__app_id = app_id
        self.__channels = [channels] if isinstance(channels, str) else list(channels)
        self.__to = [to] if isinstance(to, str) else list(to)
        self.__urgency = urgency
        self.__timeout = seconds(timeout)
        self.__connect = connect
        self.__min = Level.TRACE if "level" in slot or "filter" in slot else Level.ERROR

    @override
    def enabled(self, level: int, target: str) -> bool:
        return level >= self.__min

    def body(self, entries: Sequence[Entry]) -> str:
        """Builds the JSON payload for EchoWing `/api/v1/notify`."""
        m = meta()
        top = max(e.record.level for e in entries)
        n = len(entries)
        urgency = self.__urgency or ("urgent" if top >= Level.FATAL else "normal")
        metadata: dict[str, object] = {"level": top.name, "count": n}
        if m.app:
            metadata["app"] = m.app
        if m.env:
            metadata["env"] = m.env
        if m.instance:
            metadata["instance"] = m.instance
        payload: dict[str, object] = {
            "title": f"[{m.app}] {n} {top.label(compat())} record{'' if n == 1 else 's'}",
            "content": "".join(e.line + "\n" for e in entries),
            "urgency": urgency,
            "metadata": metadata,
        }
        if self.__channels:
            payload["channels"] = list(self.__channels)
        if self.__to:
            payload["to"] = list(self.__to)
        return json.dumps(payload, separators=(",", ":"))

    @override
    def emit(self, entry: Entry) -> None:
        self.emit_batch([entry])

    @override
    def emit_batch(self, entries: Sequence[Entry]) -> None:
        if not entries:
            return
        m = meta()
        data = self.body(entries).encode()
        headers = {
            "Content-Type": "application/json",
            "X-USERID": self.__user_id or "serlog",
            "X-APPID": self.__app_id or m.app or "serlog",
        }
        req = urllib.request.Request(self.__url, data, headers)
        try:
            with urllib.request.urlopen(req, timeout=self.__timeout):
                return
        except urllib.error.HTTPError as e:
            if 400 <= e.code < 500 and e.code != 429:
                raise Rejected(f"echowing answered {e.code}") from e
            raise OSError(f"echowing answered {e.code}") from e

    def __base(self) -> str:
        i = self.__url.find("/api/v1/")
        return self.__url[:i] if i >= 0 else self.__url.rstrip("/")

    @override
    def ready(self) -> None:
        if not self.__url.startswith(("http://", "https://")):
            raise ConfigError(f"echowing url {self.__url!r} is not http or https")
        if self.__connect:
            with urllib.request.urlopen(f"{self.__base()}/health", timeout=self.__timeout):
                pass

    @override
    def queued(self) -> Queue:
        return Queue(1024, batch=1000, wait=60)

    @override
    def options(self) -> dict[str, object]:
        out: dict[str, object] = {"url": self.__url}
        if self.__user_id:
            out["user_id"] = self.__user_id
        if self.__app_id:
            out["app_id"] = self.__app_id
        if self.__channels:
            out["channels"] = list(self.__channels)
        if self.__to:
            out["to"] = list(self.__to)
        if self.__urgency:
            out["urgency"] = self.__urgency
        if self.__timeout != 10:
            out["timeout"] = show_time(self.__timeout)
        if self.__connect:
            out["connect"] = True
        return out
