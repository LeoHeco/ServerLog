import asyncio
from abc import ABC, abstractmethod
from enum import Enum, auto, IntEnum


class LogLevel(IntEnum):
    TRACE = auto()
    DEBUG = auto()
    INFO  = auto()
    WARN  = auto()
    ERROR = auto()

class LogType(Enum):
    TEXT = auto()
    JSON = auto()

class MetaLogger(ABC):

    def __init__(self, **kw):
        for k,v in kw.items():
            setattr(self, k, v)

    enabled: bool = True

    log_type: LogType   = LogType.JSON
    log_time: bool      = False
    log_meta: str       = ""
    app_name: str       = "ServerLog"
    log_level: LogLevel = LogLevel.INFO

    app_env: str        = "production"
    instance_id: str    = "default"

    @abstractmethod
    async def log(self, message: str | dict, level: LogLevel):
        pass

    async def trace(self, message: str | dict):
        if self.log_level > LogLevel.TRACE:
            return None
        return await self.log(message, LogLevel.TRACE)

    async def debug(self, message: str | dict):
        if self.log_level > LogLevel.DEBUG:
            return None
        return await self.log(message, LogLevel.DEBUG)

    async def info(self, message: str | dict):
        if self.log_level > LogLevel.INFO:
            return None
        return await self.log(message, LogLevel.INFO)

    async def warn(self, message: str | dict):
        if self.log_level > LogLevel.WARN:
            return None
        return await self.log(message, LogLevel.WARN)

    async def error(self, message: str | dict):
        if self.log_level > LogLevel.ERROR:
            return None
        return await self.log(message, LogLevel.ERROR)

    def log_sync(self, message: str | dict, level: LogLevel):
        coro = self.log(message, level)
        try:
            loop = asyncio.get_running_loop()
            import nest_asyncio
            nest_asyncio.apply(loop)
            task = asyncio.create_task(coro)
            loop.run_until_complete(task)
            return task.result()
        except RuntimeError:
            with asyncio.Runner() as runner:
                return runner.run(coro)

    def trace_sync(self, message: str | dict):
        if self.log_level > LogLevel.TRACE:
            return None
        return self.log_sync(message, LogLevel.TRACE)

    def debug_sync(self, message: str | dict):
        if self.log_level > LogLevel.DEBUG:
            return None
        return self.log_sync(message, LogLevel.DEBUG)

    def info_sync(self, message: str | dict):
        if self.log_level > LogLevel.INFO:
            return None
        return self.log_sync(message, LogLevel.INFO)

    def warn_sync(self, message: str | dict):
        if self.log_level > LogLevel.WARN:
            return None
        return self.log_sync(message, LogLevel.WARN)

    def error_sync(self, message: str | dict):
        if self.log_level > LogLevel.ERROR:
            return None
        return self.log_sync(message, LogLevel.ERROR)