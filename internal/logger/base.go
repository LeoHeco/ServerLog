package logger

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"time"
)

type LogLevel int

const (
	TRACE LogLevel = iota + 1
	DEBUG
	INFO
	WARN
	ERROR
)

func (l LogLevel) String() string {
	switch l {
	case TRACE:
		return "TRACE"
	case DEBUG:
		return "DEBUG"
	case INFO:
		return "INFO"
	case WARN:
		return "WARN"
	case ERROR:
		return "ERROR"
	default:
		return "UNKNOWN"
	}
}

func ParseLogLevel(level string) LogLevel {
	switch level {
	case "TRACE":
		return TRACE
	case "DEBUG":
		return DEBUG
	case "INFO":
		return INFO
	case "WARN":
		return WARN
	case "ERROR":
		return ERROR
	default:
		return INFO
	}
}

type LogType int

const (
	TEXT LogType = iota + 1
	JSON
)

func (t LogType) String() string {
	switch t {
	case TEXT:
		return "TEXT"
	case JSON:
		return "JSON"
	default:
		return "UNKNOWN"
	}
}

func ParseLogType(logType string) LogType {
	switch logType {
	case "TEXT":
		return TEXT
	case "JSON":
		return JSON
	default:
		return JSON
	}
}

type Logger interface {
	Log(message interface{}, level LogLevel, callerInfo map[string]interface{})
	Trace(message interface{})
	Debug(message interface{})
	Info(message interface{})
	Warn(message interface{})
	Error(message interface{})
	SetAppName(name string)
}

type BaseLogger struct {
	enabled    bool
	logType    LogType
	logTime    bool
	logMeta    string
	appName    string
	logLevel   LogLevel
	appEnv     string
	instanceId string
	mu         sync.RWMutex
}

func NewBaseLogger(config map[string]interface{}) *BaseLogger {
	logger := &BaseLogger{
		enabled:    true,
		logType:    JSON,
		logTime:    false,
		logMeta:    "",
		appName:    "ServerLog",
		logLevel:   INFO,
		appEnv:     "production",
		instanceId: "default",
	}

	if enabled, ok := config["enabled"].(bool); ok {
		logger.enabled = enabled
	}
	if logType, ok := config["logType"].(string); ok {
		logger.logType = ParseLogType(logType)
	}
	if logTime, ok := config["logTime"].(bool); ok {
		logger.logTime = logTime
	}
	if logMeta, ok := config["logMeta"].(string); ok {
		logger.logMeta = logMeta
	}
	if appName, ok := config["appName"].(string); ok {
		logger.appName = appName
	}
	if logLevel, ok := config["logLevel"].(string); ok {
		logger.logLevel = ParseLogLevel(logLevel)
	}
	if appEnv, ok := config["appEnv"].(string); ok {
		logger.appEnv = appEnv
	}
	if instanceId, ok := config["instanceId"].(string); ok {
		logger.instanceId = instanceId
	}

	return logger
}

func (b *BaseLogger) Enabled() bool {
	return b.enabled
}

func (b *BaseLogger) LogLevel() LogLevel {
	return b.logLevel
}

func (b *BaseLogger) LogType() LogType {
	return b.logType
}

func (b *BaseLogger) AppName() string {
	return b.appName
}

func (b *BaseLogger) AppEnv() string {
	return b.appEnv
}

func (b *BaseLogger) InstanceId() string {
	return b.instanceId
}

func (b *BaseLogger) LogMeta() string {
	return b.logMeta
}

func (b *BaseLogger) LogTime() bool {
	return b.logTime
}

func (b *BaseLogger) FormatMessage(message interface{}) string {
	return b.formatMessage(message)
}

func (b *BaseLogger) FormatTimestamp() string {
	return b.formatTimestamp()
}

func (b *BaseLogger) Log(message interface{}, level LogLevel, callerInfo map[string]interface{}) {}

func (b *BaseLogger) Trace(message interface{}) {
	if b.logLevel > TRACE {
		return
	}
	b.Log(message, TRACE, b.getCallerInfo())
}

func (b *BaseLogger) Debug(message interface{}) {
	if b.logLevel > DEBUG {
		return
	}
	b.Log(message, DEBUG, b.getCallerInfo())
}

func (b *BaseLogger) Info(message interface{}) {
	if b.logLevel > INFO {
		return
	}
	b.Log(message, INFO, b.getCallerInfo())
}

func (b *BaseLogger) Warn(message interface{}) {
	if b.logLevel > WARN {
		return
	}
	b.Log(message, WARN, b.getCallerInfo())
}

func (b *BaseLogger) Error(message interface{}) {
	if b.logLevel > ERROR {
		return
	}
	b.Log(message, ERROR, b.getCallerInfo())
}

func (b *BaseLogger) SetAppName(name string) {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.appName = name
}

func (b *BaseLogger) getCallerInfo() map[string]interface{} {
	pc := make([]uintptr, 10)
	n := runtime.Callers(3, pc)
	if n == 0 {
		return map[string]interface{}{}
	}

	pc = pc[:n]
	frames := runtime.CallersFrames(pc)

	skipFunctions := map[string]bool{
		"getCallerInfo": true,
		"Log":           true,
		"Trace":         true,
		"Debug":         true,
		"Info":          true,
		"Warn":          true,
		"Error":         true,
	}

	for {
		frame, more := frames.Next()
		if !strings.Contains(frame.File, "runtime/") && !strings.Contains(frame.File, "serverlog/") {
			if !skipFunctions[frame.Function] {
				funcName := frame.Function
				if idx := strings.LastIndex(funcName, "."); idx != -1 {
					funcName = funcName[idx+1:]
				}

				return map[string]interface{}{
					"file":     b.makePathRelative(frame.File),
					"line":     frame.Line,
					"function": funcName,
				}
			}
		}
		if !more {
			break
		}
	}

	return map[string]interface{}{}
}

func (b *BaseLogger) GetCallerInfo() map[string]interface{} {
	return b.getCallerInfo()
}

func (b *BaseLogger) makePathRelative(absPath string) string {
	wd, err := os.Getwd()
	if err != nil {
		return filepath.ToSlash(absPath)
	}

	relPath, err := filepath.Rel(wd, absPath)
	if err != nil {
		return filepath.ToSlash(absPath)
	}

	if strings.HasPrefix(relPath, "..") {
		return filepath.ToSlash(absPath)
	}

	if !strings.HasPrefix(relPath, ".") {
		relPath = "./" + relPath
	}

	return filepath.ToSlash(relPath)
}

func (b *BaseLogger) formatMessage(message interface{}) string {
	switch v := message.(type) {
	case string:
		return v
	case error:
		return v.Error()
	default:
		return fmt.Sprintf("%v", v)
	}
}

func (b *BaseLogger) formatTimestamp() string {
	if !b.logTime {
		return ""
	}
	return time.Now().Format("2006-01-02 15:04:05")
}
