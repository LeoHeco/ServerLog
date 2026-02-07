package logger

import (
	"fmt"
	"os"
	"strings"
)

const (
	ColorReset    = "\033[0m"
	ColorBold     = "\033[1m"
	ColorBlueBG   = "\033[44m"
	ColorPurpleBG = "\033[45m"
	ColorGreenBG  = "\033[42m"
	ColorYellowBG = "\033[43m"
	ColorRedBG    = "\033[41m"
	ColorWhite    = "\033[37m"
	ColorGray     = "\033[90m"
)

const (
	TraceColor = ColorBold + ColorWhite + ColorBlueBG
	DebugColor = ColorBold + ColorWhite + ColorPurpleBG
	InfoColor  = ColorBold + ColorWhite + ColorGreenBG
	WarnColor  = ColorBold + ColorWhite + ColorYellowBG
	ErrorColor = ColorBold + ColorWhite + ColorRedBG
)

type ConsoleLogger struct {
	*BaseLogger
	logColor bool
}

func NewConsoleLogger(config map[string]interface{}) *ConsoleLogger {
	baseLogger := NewBaseLogger(config)

	logger := &ConsoleLogger{
		BaseLogger: baseLogger,
		logColor:   true,
	}

	if logColor, ok := config["logColor"].(bool); ok {
		logger.logColor = logColor
	}

	return logger
}

func (c *ConsoleLogger) Log(message interface{}, level LogLevel, callerInfo map[string]interface{}) {
	if !c.enabled || level < c.logLevel {
		return
	}

	messageStr := c.formatMessage(message)

	if c.logType == TEXT {
		c.logText(messageStr, level, callerInfo)
	} else {
		c.logJSON(messageStr, level, callerInfo)
	}
}

func (c *ConsoleLogger) logText(message string, level LogLevel, callerInfo map[string]interface{}) {
	timestamp := c.formatTimestamp()

	location := ""
	if file, ok := callerInfo["file"].(string); ok && file != "" {
		line, _ := callerInfo["line"].(int)
		function, _ := callerInfo["function"].(string)
		location = fmt.Sprintf("(%s:%d::%s)", file, line, function)
	}

	metaParts := []string{}
	if c.logMeta != "" {
		metaParts = append(metaParts, c.logMeta)
	}
	if c.appName != "" {
		metaParts = append(metaParts, c.appName)
	}
	if c.appEnv != "" {
		metaParts = append(metaParts, c.appEnv)
	}
	if c.instanceId != "" {
		metaParts = append(metaParts, c.instanceId)
	}
	meta := ""
	if len(metaParts) > 0 {
		meta = "[" + strings.Join(metaParts, "|") + "]"
	}

	var levelText string
	if c.logColor {
		levelText = c.getColoredLevel(level)
		if timestamp != "" {
			timestamp = ColorGray + timestamp + ColorReset + " "
		}
		if meta != "" {
			meta = ColorGray + meta + ColorReset
		}
		if location != "" {
			location = ColorGray + location + ColorReset
		}
	} else {
		levelText = fmt.Sprintf("[%s]", level)
	}

	logLine := fmt.Sprintf("%s%s %s %s: %s", timestamp, levelText, meta, location, message)

	if level == ERROR {
		fmt.Fprintln(os.Stderr, logLine)
	} else {
		fmt.Fprintln(os.Stdout, logLine)
	}
}

func (c *ConsoleLogger) logJSON(message string, level LogLevel, callerInfo map[string]interface{}) {
	logData := map[string]interface{}{
		"level":   level.String(),
		"message": message,
	}

	if c.logTime {
		logData["time"] = c.formatTimestamp()
	}
	if c.logMeta != "" {
		logData["meta"] = c.logMeta
	}
	if c.appName != "" {
		logData["name"] = c.appName
	}
	if c.appEnv != "" {
		logData["env"] = c.appEnv
	}
	if c.instanceId != "" {
		logData["instanceId"] = c.instanceId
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

	jsonStr := fmt.Sprintf(`{"level":"%s","message":"%s"`, level.String(), strings.ReplaceAll(message, `"`, `\"`))

	if c.logTime {
		jsonStr += fmt.Sprintf(`,"time":"%s"`, c.formatTimestamp())
	}
	if c.appName != "" {
		jsonStr += fmt.Sprintf(`,"name":"%s"`, c.appName)
	}

	jsonStr += "}"

	if level == ERROR {
		fmt.Fprintln(os.Stderr, jsonStr)
	} else {
		fmt.Fprintln(os.Stdout, jsonStr)
	}
}

func (c *ConsoleLogger) getColoredLevel(level LogLevel) string {
	switch level {
	case TRACE:
		return TraceColor + "[TRACE]" + ColorReset
	case DEBUG:
		return DebugColor + "[DEBUG]" + ColorReset
	case INFO:
		return InfoColor + "[INFO]" + ColorReset
	case WARN:
		return WarnColor + "[WARN]" + ColorReset
	case ERROR:
		return ErrorColor + "[ERROR]" + ColorReset
	default:
		return "[UNKNOWN]"
	}
}
