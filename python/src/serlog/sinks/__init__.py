"""The reference sinks."""

from .console import Console
from .echowing import EchoWing
from .file import File, Rotate
from .loki import Loki
from .mail import Mail
from .memory import Memory

EchoWingSink = EchoWing

__all__ = ["Console", "EchoWing", "EchoWingSink", "File", "Loki", "Mail", "Memory", "Rotate"]
