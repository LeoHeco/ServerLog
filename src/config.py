import yaml
import uuid
from dataclasses import dataclass, field, asdict
from pathlib import Path

from .meta import LogType, LogLevel


@dataclass
class AppConfig:
    app_name: str = "Server Log"
    app_env: str = "dev"
    log_type: LogType = LogType.JSON
    log_time: bool = True
    log_meta: str = ""
    log_level: LogLevel = LogLevel.TRACE
    instance_id: str = field(default_factory=lambda: str(uuid.uuid4()))


@dataclass
class ConsoleConfig:
    enabled: bool = True
    log_level: LogLevel = LogLevel.TRACE
    log_type: LogType = LogType.JSON
    log_color: bool = True


@dataclass
class FileConfig:
    enabled: bool = True
    log_level: LogLevel = LogLevel.TRACE
    log_type: LogType = LogType.JSON
    path: Path = Path("./logs/server.log")


@dataclass
class AlloyConfig:
    enabled: bool = True
    log_level: LogLevel = LogLevel.TRACE
    log_type: LogType = LogType.JSON
    url: str = "http://loki-host:7788/loki/api/v1/push"
    retry_times: int = 3
    retry_delay: float = 1.0


@dataclass
class SMTPConfig:
    smtp_host: str = "smtp.qq.com"
    smtp_port: int = 465
    smtp_username: str = "haxxorbunny@qq.com"
    smtp_password: str = "REDACTED_SMTP_PASSWORD"
    use_tls: bool = True
    default_from: str = "haxxorbunny@qq.com"
    recipients: list[str] = field(default_factory=lambda: ["chengkelfan@qq.com"])


@dataclass
class EmailConfig:
    enabled: bool = True
    log_level: LogLevel = LogLevel.TRACE
    log_type: LogType = LogType.JSON


@dataclass
class Config:
    app: AppConfig
    console: ConsoleConfig
    file: FileConfig
    alloy: AlloyConfig
    email: EmailConfig
    smtp: SMTPConfig


class ConfigLoader:
    def __new__(cls, *args, **kwargs):
        if cls.__inst is None:
            cls.__inst = super().__new__(cls)
        return cls.__inst
    
    def __init__(self, config_file: str = None):
        if hasattr(self, '__init') and self.__init:
            return
        self.__init = True
        if config_file is None:
            config_file = Path(__file__).parent.parent / "config.yaml"
        self.config_file = str(Path(config_file).resolve())
        self.config = self.load()

    def load(self) -> Config:  # 实际应该是 Config 类型
        try:
            with open(self.config_file, 'r', encoding='utf-8') as f:
                yaml_data = yaml.safe_load(f)
        except FileNotFoundError:
            raise FileNotFoundError(
                f"配置文件不存在: {self.config_file}\n"
                f"请确保文件位于正确位置:\n"
                f"类文件: {Path(__file__).resolve()}\n"
                f"期望的配置文件: {self.config_file}"
            )
        except yaml.YAMLError as e:
            raise ValueError(f"YAML解析错误: {e}")
        except Exception as e:
            raise RuntimeError(f"读取配置文件失败: {e}")

        return self.__parse_config(yaml_data)

    @staticmethod
    def __parse_config(data: dict) -> Config:
        app_data = data.get('App', {})
        instance_id = app_data.get('InstanceId', '')
        if not instance_id:
            instance_id = str(uuid.uuid4())
        app_config = AppConfig(
            app_name=app_data.get('Name', 'Server Log'),
            app_env=app_data.get('Env', 'dev'),
            log_type=LogType[app_data.get('Type', 'JSON')],
            log_time=app_data.get('Time', True),
            log_meta=app_data.get('Meta', ''),
            log_level=LogLevel[app_data.get('Level', 'TRACE')],
            instance_id=instance_id,
        )

        console_data = data.get('Console', {})
        console_config = ConsoleConfig(
            enabled=console_data.get('Enabled', True),
            log_level=LogLevel[console_data.get('Level', 'TRACE')],
            log_type=LogType[console_data.get('Type', 'TEXT')],
            log_color=console_data.get('Color', True)
        )

        file_data = data.get('File', {})
        file_config = FileConfig(
            enabled=file_data.get('Enabled', False),
            log_level=LogLevel[file_data.get('Level', 'TRACE')],
            log_type=LogType[file_data.get('Type', 'JSON')],
            path=Path(file_data.get('Path', './logs/server.log'))
        )

        alloy_data = data.get('Alloy', {})
        alloy_config = AlloyConfig(
            enabled=alloy_data.get('Enabled', True),
            log_level=LogLevel[alloy_data.get('Level', 'TRACE')],
            log_type=LogType[alloy_data.get('Type', 'JSON')],
            url=alloy_data.get('Url', 'http://loki-host:7788/loki/api/v1/push'),
            retry_times=alloy_data.get('RetryTimes', 3),
            retry_delay=alloy_data.get('RetryDelay', 1.0)
        )

        email_data = data.get('Email', {})
        email_config = EmailConfig(
            enabled=email_data.get('Enabled', False),
            log_level=LogLevel[email_data.get('Level', 'TRACE')],
            log_type=LogType[email_data.get('Type', 'JSON')]
        )

        smtp_data = data.get('SMTP', {})
        smtp_config = SMTPConfig(
            smtp_host=smtp_data.get('Host', 'smtp.qq.com'),
            smtp_port=smtp_data.get('Port', 465),
            smtp_username=smtp_data.get('Username', 'haxxorbunny@qq.com'),
            smtp_password=smtp_data.get('Password', 'REDACTED_SMTP_PASSWORD'),
            use_tls=smtp_data.get('TLS', True),
            default_from=smtp_data.get('DefaultFrom', 'haxxorbunny@qq.com'),
            recipients=smtp_data.get('Recipients', ['chengkelfan@qq.com'])
        )

        return Config(
            app=app_config,
            console=console_config,
            file=file_config,
            alloy=alloy_config,
            email=email_config,
            smtp=smtp_config
        )

    def get_app_config(self) -> dict:
        return asdict(self.config.app)

    def get_console_config(self) -> dict:
        return self.get_app_config() | asdict(self.config.console)

    def get_file_config(self) -> dict:
        return self.get_app_config() | asdict(self.config.file)

    def get_alloy_config(self) -> dict:
        return self.get_app_config() | asdict(self.config.alloy)

    def get_email_config(self) -> dict:
        return self.get_app_config() | asdict(self.config.email) | asdict(self.config.smtp)
