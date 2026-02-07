package alloy

import (
	"bytes"
	"encoding/json"
	"fmt"
	"net/http"
	"strings"
	"time"

	"serverlog/internal/logger"
)

type AlloyLogger struct {
	*logger.BaseLogger
	url        string
	retryTimes int
	retryDelay float64
}

func NewAlloyLogger(config map[string]interface{}) *AlloyLogger {
	baseLogger := logger.NewBaseLogger(config)

	loggerInst := &AlloyLogger{
		BaseLogger: baseLogger,
		url:        "http://localhost:7788/loki/api/v1/push",
		retryTimes: 3,
		retryDelay: 1.0,
	}

	if url, ok := config["url"].(string); ok {
		loggerInst.url = url
	}
	if retryTimes, ok := config["retryTimes"].(int); ok {
		loggerInst.retryTimes = retryTimes
	}
	if retryDelay, ok := config["retryDelay"].(float64); ok {
		loggerInst.retryDelay = retryDelay
	}

	return loggerInst
}

func (a *AlloyLogger) Log(message interface{}, level logger.LogLevel, callerInfo map[string]interface{}) {
	if !a.Enabled() || level < a.LogLevel() {
		return
	}

	messageStr := a.FormatMessage(message)
	go a.sendToAlloyAsync(messageStr, level, callerInfo)
}

func (a *AlloyLogger) sendToAlloyAsync(message string, level logger.LogLevel, callerInfo map[string]interface{}) {
	for attempt := 0; attempt < a.retryTimes; attempt++ {
		if err := a.sendToAlloy(message, level, callerInfo); err == nil {
			return
		}

		if attempt < a.retryTimes-1 {
			time.Sleep(time.Duration(a.retryDelay*1000) * time.Millisecond)
		}
	}
}

func (a *AlloyLogger) sendToAlloy(message string, level logger.LogLevel, callerInfo map[string]interface{}) error {
	timestampNs := time.Now().UnixNano()
	levelName := level.String()

	labels := map[string]string{
		"job":   a.AppName(),
		"level": strings.ToLower(levelName),
	}

	var logLine string
	if a.LogType() == logger.JSON {
		logData := map[string]interface{}{
			"level":   levelName,
			"message": message,
		}

		if a.LogTime() {
			logData["time"] = a.FormatTimestamp()
		}
		if a.AppName() != "" {
			logData["name"] = a.AppName()
		}
		if a.AppEnv() != "" {
			logData["env"] = a.AppEnv()
		}
		if a.InstanceId() != "" {
			logData["instanceId"] = a.InstanceId()
		}
		if a.LogMeta() != "" {
			logData["meta"] = a.LogMeta()
		}

		if file, ok := callerInfo["file"].(string); ok && file != "" {
			logData["file"] = file
			if line, ok := callerInfo["line"].(int); ok {
				logData["line"] = line
			}
			if function, ok := callerInfo["function"].(string); ok {
				logData["function"] = function
			}
		}

		jsonData, err := json.Marshal(logData)
		if err != nil {
			return fmt.Errorf("failed to marshal JSON: %v", err)
		}
		logLine = string(jsonData)
	} else {
		timestamp := ""
		if a.LogTime() {
			timestamp = a.FormatTimestamp() + " "
		}

		metaParts := []string{}
		if a.LogMeta() != "" {
			metaParts = append(metaParts, a.LogMeta())
		}
		if a.AppName() != "" {
			metaParts = append(metaParts, a.AppName())
		}
		if a.AppEnv() != "" {
			metaParts = append(metaParts, a.AppEnv())
		}
		if a.InstanceId() != "" {
			metaParts = append(metaParts, a.InstanceId())
		}
		meta := ""
		if len(metaParts) > 0 {
			meta = "[" + strings.Join(metaParts, "|") + "] "
		}

		location := ""
		if file, ok := callerInfo["file"].(string); ok && file != "" {
			line, _ := callerInfo["line"].(int)
			function, _ := callerInfo["function"].(string)
			location = fmt.Sprintf("(%s:%d::%s) ", file, line, function)
		}

		logLine = fmt.Sprintf("[%s] %s%s%s: %s", levelName, timestamp, meta, location, message)
	}

	payload := map[string]interface{}{
		"streams": []map[string]interface{}{
			{
				"stream": labels,
				"values": [][]interface{}{
					{fmt.Sprintf("%d", timestampNs), logLine},
				},
			},
		},
	}

	jsonData, err := json.Marshal(payload)
	if err != nil {
		return fmt.Errorf("failed to marshal payload: %v", err)
	}

	resp, err := http.Post(a.url, "application/json", bytes.NewBuffer(jsonData))
	if err != nil {
		return fmt.Errorf("HTTP request failed: %v", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != 200 && resp.StatusCode != 204 {
		return fmt.Errorf("HTTP request failed with status: %d", resp.StatusCode)
	}

	return nil
}
