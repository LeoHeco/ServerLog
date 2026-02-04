import json
import time
import aiosmtplib
from email.mime.text import MIMEText
from email.mime.multipart import MIMEMultipart
import jinja2
from pathlib import Path

from .meta import LogLevel, MetaLogger


class EmailLogger(MetaLogger):

    smtp_host: str = "smtp.qq.com"
    smtp_port: int = 465
    smtp_username: str = "haxxorbunny@qq.com"
    smtp_password: str = "REDACTED_SMTP_PASSWORD"
    use_tls: bool = True
    default_from: str = "haxxorbunny@qq.com"
    recipients: list[str] = ["chengkelfan@qq.com"]

    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        template_dir = Path(__file__).parent.parent / "templates"
        self._template_env = jinja2.Environment(
            loader=jinja2.FileSystemLoader(str(template_dir)),
            autoescape=True
        )
        self._template_env.filters['tojson'] = lambda obj: json.dumps(
            obj, ensure_ascii=False, indent=2
        )

    @staticmethod
    def _get_colors(level: LogLevel) -> tuple:
        colors = {
            LogLevel.TRACE: ("#4a86e8", "#4a86e8"),
            LogLevel.DEBUG: ("#9fc5e8", "#9fc5e8"),
            LogLevel.INFO: ("#6aa84f", "#6aa84f"),
            LogLevel.WARN: ("#ff9900", "#ff9900"),
            LogLevel.ERROR: ("#cc0000", "#cc0000"),
        }
        return colors.get(level, ("#666666", "#666666"))

    async def log(self, message: str | dict, level: LogLevel, **kwargs) -> None:

        if (not self.enabled) or (level < self.log_level): return None

        header_color, level_color = self._get_colors(level)

        meta_data = {}
        if self.log_meta:
            meta_data['logger'] = self.log_meta
        if self.log_time:
            meta_data['timestamp'] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime())

        template = self._template_env.get_template("mail.html")
        html_content = template.render(
            level=level.name,
            app_name=self.app_name,
            message=json.dumps(message, ensure_ascii=False) if isinstance(message, dict) else str(message),
            send_time=time.strftime("%Y-%m-%d %H:%M:%S", time.localtime()),
            header_color=header_color,
            level_color=level_color,
            meta_data=(meta_data | kwargs) if meta_data else kwargs,
            app_env=self.app_env,
            instance_id=self.instance_id,
        )

        msg = MIMEMultipart('alternative')
        msg['Subject'] = f"ServerLog - {level.name} - {self.app_name or 'App'}"
        msg['From'] = f"{self.default_from}"
        msg['To'] = ', '.join(self.recipients)

        html_part = MIMEText(html_content, 'html', 'utf-8')
        msg.attach(html_part)

        client = aiosmtplib.SMTP(
            hostname=self.smtp_host,
            port=self.smtp_port,
            use_tls=self.use_tls
        )

        await client.connect()
        await client.login(self.smtp_username, self.smtp_password)
        await client.send_message(msg)
        await client.quit()

        return None
