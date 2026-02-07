# Server Log

全禾可生态通用的日志 Sub Module ...

> go mod tidy

> git submodule add -b golang git@github.com:Lfan-ke/ServerLog.git logger
>
> git submodule update --init --recursive

```go
import (
    "serverlog/pkg/serverlog"
)

func main() {
    serverlog.SetAppName("My App")
    serverlog.Info("应用程序启动")
}
```
