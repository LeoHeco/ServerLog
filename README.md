# Server Log

全禾可生态通用的日志 Sub Module ...

> go mod tidy

> git submodule add -b golang git@github.com:Lfan-ke/ServerLog.git logger
>
> git submodule update --init --recursive

## 示例

### main.go

```go
import (
    logger "logger/pkg/serverlog"
)

func main() {
    logger.SetAppName("My App")
    logger.Info("应用程序启动")
}
```

### go.mod

```mod
require logger v0.0.0
replace logger => ./logger
```
