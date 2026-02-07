package serverlog

import (
	"fmt"
	"sync"

	"serverlog/internal/alloy"
	"serverlog/internal/config"
	"serverlog/internal/logger"
)

type ServerLogger struct {
	loggers []logger.Logger
	config  *config.ConfigLoader
	mu      sync.RWMutex
}

var (
	serverLoggerInstance *ServerLogger
	serverLoggerOnce     sync.Once
)

func GetServerLogger() *ServerLogger {
	serverLoggerOnce.Do(func() {
		cfg := config.GetConfigLoader()

		serverLogger := &ServerLogger{
			config: cfg,
		}

		consoleConfig := cfg.GetConsoleConfig()
		if enabled, ok := consoleConfig["enabled"].(bool); ok && enabled {
			consoleLogger := logger.NewConsoleLogger(consoleConfig)
			serverLogger.loggers = append(serverLogger.loggers, consoleLogger)
		}

		fileConfig := cfg.GetFileConfig()
		if enabled, ok := fileConfig["enabled"].(bool); ok && enabled {
			fileLogger, err := logger.NewFileLogger(fileConfig)
			if err == nil {
				serverLogger.loggers = append(serverLogger.loggers, fileLogger)
			} else {
				fmt.Printf("Failed to create file logger: %v\n", err)
			}
		}

		emailConfig := cfg.GetEmailConfig()
		if enabled, ok := emailConfig["enabled"].(bool); ok && enabled {
			emailLogger, err := logger.NewEmailLogger(emailConfig)
			if err == nil {
				serverLogger.loggers = append(serverLogger.loggers, emailLogger)
			} else {
				fmt.Printf("Failed to create email logger: %v\n", err)
			}
		}

		alloyConfig := cfg.GetAlloyConfig()
		if enabled, ok := alloyConfig["enabled"].(bool); ok && enabled {
			alloyLogger := alloy.NewAlloyLogger(alloyConfig)
			serverLogger.loggers = append(serverLogger.loggers, alloyLogger)
		}

		serverLoggerInstance = serverLogger
	})

	return serverLoggerInstance
}

func (s *ServerLogger) Log(message interface{}, level logger.LogLevel) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	baseLogger := logger.NewBaseLogger(map[string]interface{}{})
	callerInfo := baseLogger.GetCallerInfo()

	for _, logger := range s.loggers {
		logger.Log(message, level, callerInfo)
	}
}

func (s *ServerLogger) Trace(message interface{}) {
	s.Log(message, logger.TRACE)
}

func (s *ServerLogger) Debug(message interface{}) {
	s.Log(message, logger.DEBUG)
}

func (s *ServerLogger) Info(message interface{}) {
	s.Log(message, logger.INFO)
}

func (s *ServerLogger) Warn(message interface{}) {
	s.Log(message, logger.WARN)
}

func (s *ServerLogger) Error(message interface{}) {
	s.Log(message, logger.ERROR)
}

func (s *ServerLogger) SetAppName(name string) {
	s.mu.Lock()
	defer s.mu.Unlock()

	s.config.SetAppName(name)
	for _, logger := range s.loggers {
		logger.SetAppName(name)
	}
}
