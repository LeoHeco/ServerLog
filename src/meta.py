import asyncio, os, inspect
from abc import ABC, abstractmethod
from enum import Enum, auto, IntEnum


class LogLevel(IntEnum):
    TRACE = 10
    DEBUG = 20
    INFO  = 30
    WARN  = 40
    ERROR = 50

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
    async def log(self, message: str | dict, level: LogLevel, **kwargs):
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

    @staticmethod
    def get_caller_info() -> dict:
        """获取调用者信息"""
        try:
            stack = inspect.stack()

            skip_functions = {
                'get_caller_info', 'log', 'info_sync', 'debug_sync',
                'error_sync', 'warn_sync', 'trace_sync', 'warning_sync',
                'log_sync', 'error', 'warn', 'info', 'trace', 'debug',
                '_run', '_run_once', 'run_forever', 'run_until_complete',
                'run', '_run_until_complete_future', '_run_until_complete_cb',
            }

            skip_file_keywords = {
                'asyncio\\', 'asyncio/',
                'lib\\asyncio\\', 'lib/asyncio/',
            }

            for frame_info in stack:
                if frame_info.function in skip_functions:
                    continue

                filename = frame_info.filename
                skip = False
                for keyword in skip_file_keywords:
                    if keyword in filename:
                        skip = True
                        break

                if skip:
                    continue

                return {
                    'file': os.path.relpath(filename) if filename else '',
                    'line': frame_info.lineno,
                    'function': frame_info.function,
                }
        except Exception:
            pass
        return {'file': '', 'line': 0, 'function': ''}

    def _get_caller_info(self) -> dict:
        """向后兼容的别名"""
        return self.get_caller_info()
