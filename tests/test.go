package main

import (
	"fmt"
	logger "logger/pkg/serverlog"
	"time"
)

func main() {
	logger.SetAppName("My Go App")

	fmt.Println("开始日志测试...")

	logger.Trace("这是一条 TRACE 级别日志")
	logger.Debug("这是一条 DEBUG 级别日志")
	logger.Info("这是一条 INFO 级别日志")
	logger.Warn("这是一条 WARN 级别日志")
	logger.Error("这是一条 ERROR 级别日志")

	logger.Info(map[string]interface{}{
		"user_id": 12345,
		"action":  "login",
		"status":  "success",
		"data": map[string]interface{}{
			"ip": "192.168.1.100",
			"ua": "Mozilla/5.0",
		},
	})

	err := fmt.Errorf("数据库连接失败（仅仅是测试信息）: %v", "connection timeout")
	logger.Error(err)

	logger.Info(123)
	logger.Info(45.67)
	logger.Info([]string{"a", "b", "c"})

	fmt.Println("等待异步日志发送...")

	time.Sleep(2 * time.Second)

	fmt.Println("日志测试完成！")
}
