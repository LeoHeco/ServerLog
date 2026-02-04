from typing import Optional
from .config import ConfigLoader
from .console import ConsoleLogger
from .file import FileLogger
from .mail import EmailLogger
from .alloy import AlloyLogger
from .meta import MetaLogger, LogLevel


class ServerLogger(MetaLogger):
    __inst: Optional['ServerLogger'] = None

    def __new__(cls, *args, **kwargs):
        if cls.__inst is None:
            cls.__inst = super().__new__(cls)
        return cls.__inst

    def __init__(self, **kw):
        super().__init__(**kw)
        self.config = ConfigLoader()
        self.logger = [
            ConsoleLogger(**self.config.get_console_config()),
            FileLogger(**self.config.get_file_config()),
            EmailLogger(**self.config.get_email_config()),
            AlloyLogger(**self.config.get_alloy_config()),
        ]
        # 由于每个logger的log_level是子log独立控制的，所以这里设置一个全局的log_level开放所有权限
        self.log_level = LogLevel.TRACE

    async def log(self, message: str | dict, level: LogLevel, **kw):
        for logger in self.logger:
            if logger.enabled and logger.log_level <= level:
                await logger.log(message, level, **(kw | self.get_caller_info()))

    def set_app_name(self, app_name: str):
        for logger in self.logger:
            logger.app_name = app_name
        self.app_name = app_name
        self.config.config.app.app_name = app_name


logger = ServerLogger()

info = logger.info
debug = logger.debug
error = logger.error
warn = logger.warn
trace = logger.trace

info_sync = logger.info_sync
debug_sync = logger.debug_sync
error_sync = logger.error_sync
warn_sync = logger.warn_sync
trace_sync = logger.trace_sync

setattr(logger, 'warning', logger.warn)
setattr(logger, 'warning_sync', logger.warn_sync)

warnning = logger.warning
warnning_sync = logger.warning_sync

log = logger.log
log_sync = logger.log_sync

set_app_name = logger.set_app_name

__all__ = [
    "ServerLogger", "LogLevel", "logger",
    "info", "debug", "error", "warn", "trace", "log",
    "info_sync", "debug_sync", "error_sync", "warn_sync",
    "trace_sync", "log_sync", "set_app_name",
    "warnning", "warnning_sync",
]
