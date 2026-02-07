package main

import (
	"fmt"
	"time"

	"serverlog/pkg/serverlog"
)

func main() {
	serverlog.SetAppName("My Go App")

	fmt.Println("开始日志测试...")

	serverlog.Trace("这是一条 TRACE 级别日志")
	serverlog.Debug("这是一条 DEBUG 级别日志")
	serverlog.Info("这是一条 INFO 级别日志")
	serverlog.Warn("这是一条 WARN 级别日志")
	serverlog.Error("这是一条 ERROR 级别日志")

	serverlog.Info(map[string]interface{}{
		"user_id": 12345,
		"action":  "login",
		"status":  "success",
		"data": map[string]interface{}{
			"ip": "192.168.1.100",
			"ua": "Mozilla/5.0",
		},
	})

	err := fmt.Errorf("数据库连接失败（仅仅是测试信息）: %v", "connection timeout")
	serverlog.Error(err)

	serverlog.Info(123)
	serverlog.Info(45.67)
	serverlog.Info([]string{"a", "b", "c"})

	fmt.Println("等待异步日志发送...")

	time.Sleep(2 * time.Second)

	fmt.Println("日志测试完成！")
}
