import json
import time

from .meta import LogLevel, MetaLogger, LogType


class ConsoleLogger(MetaLogger):
    log_color: bool = True

    async def log(self, message: str | dict, level: LogLevel, **kwargs):

        if (not self.enabled) or (level < self.log_level): return None

        match self.log_type:
            case LogType.TEXT:
                file = kwargs.get('file', '')
                line = str(kwargs.get('line', 0))
                function = kwargs.get('function', '')
                location = f"({'::'.join([':'.join([file, line]), function])})"
                template = "{prefix}[{level}]{postfix} {time} {meta} {location}: {message}"
                prefix = "\u001b[94m" if self.log_color else ""
                postfix = "\u001b[0m" if self.log_color else ""
                match level:
                    case LogLevel.TRACE:
                        prefix = "\u001b[1;37;44m" if self.log_color else ""
                    case LogLevel.DEBUG:
                        prefix = "\u001b[1;37;45m" if self.log_color else ""
                    case LogLevel.INFO:
                        prefix = "\u001b[1;37;42m" if self.log_color else ""
                    case LogLevel.WARN:
                        prefix = "\u001b[1;37;43m" if self.log_color else ""
                    case LogLevel.ERROR:
                        prefix = "\u001b[1;37;41m" if self.log_color else ""
                message = template.format(
                    prefix=prefix, level=level.name,
                    time=time.strftime("%Y-%m-%d %H:%M:%S", time.localtime()) if self.log_time else "",
                    meta=f"{self.log_meta}|{self.app_name}|" +
                    f"{self.app_env}|" if self.app_env else "" +
                    f"{self.instance_id}|" if self.instance_id else "" ,
                    postfix=postfix, message=message, location=location
                )
                print(message, flush=True)
            case LogType.JSON:
                message = { "level": level.name, "message": message } | kwargs
                if self.log_time:
                    message["time"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime())
                if self.log_meta:
                    message["meta"] = self.log_meta
                if self.app_name:
                    message["name"] = self.app_name
                message = json.dumps(message, indent=2, ensure_ascii=False)
                print(message, flush=True)
