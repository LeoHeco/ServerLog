from typing import Optional
from .config import ConfigLoader
from .console import ConsoleLogger
from .file import FileLogger
from .mail import EmailLogger
from .alloy import AlloyLogger
from .meta import MetaLogger, LogLevel


class ServerLogger(MetaLogger):
    inst: Optional['ServerLogger'] = None

    def __new__(cls, *args, **kwargs):
        if cls.inst is None:
            cls.inst = super().__new__(cls)
        return cls.inst

    def __init__(self, **kw):
        super().__init__(**kw)
        self.config = ConfigLoader()
        self.logger = [
            ConsoleLogger(**self.config.get_console_config()),
            FileLogger(**self.config.get_file_config()),
            EmailLogger(**self.config.get_email_config()),
            AlloyLogger(**self.config.get_alloy_config()),
        ]

    async def log(self, message: str | dict, level: LogLevel):
        for logger in self.logger:
            if logger.enabled and logger.log_level <= level:
                await logger.log(message, level)
