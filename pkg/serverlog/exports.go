package serverlog

import (
	"serverlog/internal/config"
	"serverlog/internal/logger"
)

var loggerInstance = GetServerLogger()

func Trace(message interface{}) {
	loggerInstance.Trace(message)
}

func Debug(message interface{}) {
	loggerInstance.Debug(message)
}

func Info(message interface{}) {
	loggerInstance.Info(message)
}

func Warn(message interface{}) {
	loggerInstance.Warn(message)
}

func Error(message interface{}) {
	loggerInstance.Error(message)
}

func Log(message interface{}, level logger.LogLevel) {
	loggerInstance.Log(message, level)
}

func SetAppName(name string) {
	loggerInstance.SetAppName(name)
}

func GetConfig() *config.ConfigLoader {
	return config.GetConfigLoader()
}

func GetLogger() *ServerLogger {
	return GetServerLogger()
}

type LogLevel = logger.LogLevel

const (
	TRACE = logger.TRACE
	DEBUG = logger.DEBUG
	INFO  = logger.INFO
	WARN  = logger.WARN
	ERROR = logger.ERROR
)
