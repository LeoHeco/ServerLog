# Server Log

全禾可生态通用的日志 Sub Module ...

> go mod tidy

> git submodule add -b golang git@github.com:Lfan-ke/ServerLog.git logger
>
> git submodule update --init --recursive

```go
import (
    logger "logger/pkg/serverlog"
)

func main() {
    logger.SetAppName("My App")
    logger.Info("应用程序启动")
}
```
