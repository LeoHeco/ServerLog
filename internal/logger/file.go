package logger

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"sync"
)

type FileLogger struct {
	*BaseLogger
	logFile     string
	file        *os.File
	fileMu      sync.Mutex
	initialized bool
}

func NewFileLogger(config map[string]interface{}) (*FileLogger, error) {
	baseLogger := NewBaseLogger(config)

	logger := &FileLogger{
		BaseLogger:  baseLogger,
		logFile:     "./logs/server.log",
		initialized: false,
	}

	if path, ok := config["path"].(string); ok {
		logger.logFile = path
	}

	if logger.enabled {
		if err := logger.ensureFile(); err != nil {
			return nil, err
		}
		if err := logger.openFile(); err != nil {
			return nil, err
		}
		logger.initialized = true
	}

	return logger, nil
}

func (f *FileLogger) ensureFile() error {
	logDir := filepath.Dir(f.logFile)
	if err := os.MkdirAll(logDir, 0755); err != nil {
		return fmt.Errorf("failed to create log directory: %v", err)
	}

	if _, err := os.Stat(f.logFile); os.IsNotExist(err) {
		file, err := os.Create(f.logFile)
		if err != nil {
			return fmt.Errorf("failed to create log file: %v", err)
		}
		file.Close()
	}

	return nil
}

func (f *FileLogger) openFile() error {
	f.fileMu.Lock()
	defer f.fileMu.Unlock()

	file, err := os.OpenFile(f.logFile, os.O_APPEND|os.O_WRONLY|os.O_CREATE, 0644)
	if err != nil {
		return fmt.Errorf("failed to open log file: %v", err)
	}

	f.file = file
	return nil
}

func (f *FileLogger) Log(message interface{}, level LogLevel, callerInfo map[string]interface{}) {
	if !f.enabled || !f.initialized || level < f.logLevel {
		return
	}

	messageStr := f.formatMessage(message)

	if f.logType == TEXT {
		f.logText(messageStr, level, callerInfo)
	} else {
		f.logJSON(messageStr, level, callerInfo)
	}
}

func (f *FileLogger) logText(message string, level LogLevel, callerInfo map[string]interface{}) {
	timestamp := f.formatTimestamp()

	location := ""
	if file, ok := callerInfo["file"].(string); ok && file != "" {
		line, _ := callerInfo["line"].(int)
		function, _ := callerInfo["function"].(string)
		location = fmt.Sprintf("(%s:%d::%s)", file, line, function)
	}

	metaParts := []string{}
	if f.logMeta != "" {
		metaParts = append(metaParts, f.logMeta)
	}
	if f.appName != "" {
		metaParts = append(metaParts, f.appName)
	}
	if f.appEnv != "" {
		metaParts = append(metaParts, f.appEnv)
	}
	if f.instanceId != "" {
		metaParts = append(metaParts, f.instanceId)
	}
	meta := ""
	if len(metaParts) > 0 {
		meta = "[" + strings.Join(metaParts, "|") + "]"
	}

	logLine := fmt.Sprintf("[%s] %s %s %s: %s\n", level, timestamp, meta, location, message)

	f.fileMu.Lock()
	defer f.fileMu.Unlock()

	if f.file != nil {
		f.file.WriteString(logLine)
		f.file.Sync()
	}
}

func (f *FileLogger) logJSON(message string, level LogLevel, callerInfo map[string]interface{}) {
	logData := map[string]interface{}{
		"level":   level.String(),
		"message": message,
	}

	if f.logTime {
		logData["time"] = f.formatTimestamp()
	}
	if f.logMeta != "" {
		logData["meta"] = f.logMeta
	}
	if f.appName != "" {
		logData["name"] = f.appName
	}
	if f.appEnv != "" {
		logData["env"] = f.appEnv
	}
	if f.instanceId != "" {
		logData["instanceId"] = f.instanceId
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
		f.logText(message, level, callerInfo)
		return
	}

	logLine := string(jsonData) + "\n"

	f.fileMu.Lock()
	defer f.fileMu.Unlock()

	if f.file != nil {
		f.file.WriteString(logLine)
		f.file.Sync()
	}
}

func (f *FileLogger) Close() error {
	f.fileMu.Lock()
	defer f.fileMu.Unlock()

	if f.file != nil {
		err := f.file.Close()
		f.file = nil
		return err
	}

	return nil
}
