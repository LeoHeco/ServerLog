import json
import time
import os
from .meta import LogLevel, MetaLogger, LogType


class FileLogger(MetaLogger):
    log_file: str = "./logs/server.log"

    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        if self.enabled:
            self._ensure_file()
            self._file_handle = None
            self._open_file()

    def _ensure_file(self) -> None:
        log_dir = os.path.dirname(os.path.abspath(self.log_file))
        if not os.path.exists(log_dir):
            os.makedirs(log_dir, exist_ok=True)

        if not os.path.exists(self.log_file):
            open(self.log_file, 'w', encoding='utf-8').close()

    def _open_file(self) -> None:
        try:
            self._file_handle = open(
                self.log_file,
                'a',
                encoding='utf-8',
                buffering=1
            )
        except Exception as e:
            print(f"Failed to open log file: {e}")
            self._file_handle = None

    async def log(self, message: str | dict, level: LogLevel, **kwargs):

        if (not self.enabled) or (level < self.log_level) or (not self._file_handle): return None

        match self.log_type:
            case LogType.TEXT:
                file = kwargs.get('file', '')
                line = str(kwargs.get('line', 0))
                function = kwargs.get('function', '')
                location = f"({'::'.join([':'.join([file, line]), function])})"

                template = "[{level}] {time} {meta} {location}: {message}\n"

                meta_parts = []
                if self.log_meta:
                    meta_parts.append(self.log_meta)
                if self.app_name:
                    meta_parts.append(self.app_name)
                if self.app_env:
                    meta_parts.append(self.app_env)
                if self.instance_id:
                    meta_parts.append(self.instance_id)
                meta = "|".join(meta_parts) if meta_parts else ""

                formatted = template.format(
                    level=level.name,
                    time=time.strftime("%Y-%m-%d %H:%M:%S", time.localtime()) if self.log_time else "",
                    meta=meta, location=location,
                    message=json.dumps(message, ensure_ascii=False) if isinstance(message, dict) else str(message),
                )

                self._file_handle.write(formatted)
                self._file_handle.flush()

            case LogType.JSON:
                log_data = {
                    "level": level.name,
                    "message": message,
                } | kwargs
                if self.log_time:
                    log_data["time"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime())
                if self.log_meta:
                    log_data["meta"] = self.log_meta
                if self.app_name:
                    log_data["name"] = self.app_name
                if self.app_env:
                    log_data["env"] = self.app_env
                if self.instance_id:
                    log_data["instance_id"] = self.instance_id

                json_str = json.dumps(log_data, ensure_ascii=False) + "\n"
                self._file_handle.write(json_str)
                self._file_handle.flush()

    def close(self) -> None:
        if self.enabled and self._file_handle:
            self._file_handle.close()
            self._file_handle = None

    def __del__(self):
        self.close()
