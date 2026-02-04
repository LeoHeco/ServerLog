import aiohttp
import time
import json
import asyncio
from .meta import LogLevel, MetaLogger, LogType


class AlloyLogger(MetaLogger):

    url: str = "http://loki-host:7788/loki/api/v1/push"
    retry_times: int = 3
    retry_delay: float = 1.0

    async def log(self, message: str | dict, level: LogLevel, **kwargs) -> None:

        if (not self.enabled) or (level < self.log_level): return None

        timestamp_ns = int(time.time() * 1e9)

        labels = {
            "job": self.app_name or "server_log",
            "level": level.name.lower(),
        }

        if self.log_type == LogType.JSON:
            log_data = { "level": level.name, "message": message } | kwargs

            if self.log_time:
                log_data["time"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime())
            if self.app_name:
                log_data["name"] = self.app_name
            if self.app_env:
                log_data["env"] = self.app_env
            if self.instance_id:
                log_data["instance_id"] = self.instance_id
            if self.log_meta:
                log_data["meta"] = self.log_meta

            log_line = json.dumps(log_data, ensure_ascii=False)
        else:
            file = kwargs.get('file', '')
            line = str(kwargs.get('line', 0))
            function = kwargs.get('function', '')
            location = f"({'::'.join([':'.join([file, line]), function])})"
            template = "[{level}] {time} {meta} {location}: {message}"
            log_line = str(template.format(
                level.name,
                time.strftime("%Y-%m-%d %H:%M:%S", time.localtime()) if self.log_time else "",
                f"{self.log_meta}|{self.app_name}|" +
                f"|{self.app_env}|" if self.app_env else "" +
                f"|{self.instance_id}|" if self.instance_id else "" ,
                location, message,
            ))

        payload = {
            "streams": [{
                "stream": labels,
                "values": [[str(timestamp_ns), log_line]]
            }]
        }

        for attempt in range(self.retry_times):
            try:
                async with aiohttp.ClientSession() as session:
                    async with session.post(
                            self.url,
                            json=payload,
                            headers={"Content-Type": "application/json"}
                    ) as response:

                        if response.status in [200, 204]:
                            return None
                        else:
                            error_text = await response.text()
                            print(f"Alloy请求失败 ({response.status}): {error_text}")

            except Exception as e:
                print(f"Alloy请求错误 (尝试 {attempt + 1}/{self.retry_times}): {e}")

            if attempt < self.retry_times - 1:
                await asyncio.sleep(self.retry_delay)
