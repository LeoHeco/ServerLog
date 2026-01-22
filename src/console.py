import json
import time

from .meta import LogLevel, MetaLogger, LogType


class ConsoleLogger(MetaLogger):
    log_color: bool = True

    async def log(self, message: str | dict, level: LogLevel):

        if not self.enabled: return

        match self.log_type:
            case LogType.TEXT:
                template = "{prefix}[{level}] {time} {meta}{postfix}: {message}"
                prefix = "\033[94m" if self.log_color else ""
                postfix = "\033[0m" if self.log_color else ""
                match level:
                    case LogLevel.TRACE:
                        prefix = "\033[1;37;44m" if not self.log_color else ""
                    case LogLevel.DEBUG:
                        prefix = "\033[1;37;45m" if not self.log_color else ""
                    case LogLevel.INFO:
                        prefix = "\033[1;37;42m" if not self.log_color else ""
                    case LogLevel.WARN:
                        prefix = "\033[1;37;43m" if not self.log_color else ""
                    case LogLevel.ERROR:
                        prefix = "\033[1;37;41m" if not self.log_color else ""
                message = template.format(
                    prefix=prefix, level=level.name,
                    time=time.strftime("%Y-%m-%d %H:%M:%S", time.localtime()) if self.log_time else "",
                    meta=f"{self.log_meta}|{self.app_name}|" +
                    f"{self.app_env}|" if self.app_env else "" +
                    f"{self.instance_id}|" if self.instance_id else "" ,
                    postfix=postfix, message=message,
                )
                print(message, flush=True)
            case LogType.JSON:
                message = { "level": level.name, "message": message }
                if self.log_time:
                    message["time"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime())
                if self.log_meta:
                    message["meta"] = self.log_meta
                if self.app_name:
                    message["name"] = self.app_name
                message = json.dumps(message, indent=2, ensure_ascii=False)
                print(message, flush=True)
