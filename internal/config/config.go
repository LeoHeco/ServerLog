package config

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"sync"

	"gopkg.in/yaml.v3"
)

func getCurrentDir() string {
	_, filename, _, _ := runtime.Caller(0)
	return filepath.Dir(filename)
}

type AppConfig struct {
	Name       string `yaml:"Name"`
	Env        string `yaml:"Env"`
	Type       string `yaml:"Type"`
	Time       bool   `yaml:"Time"`
	Meta       string `yaml:"Meta"`
	Level      string `yaml:"Level"`
	InstanceId string `yaml:"InstanceId"`
}

type ConsoleConfig struct {
	Enabled bool   `yaml:"Enabled"`
	Level   string `yaml:"Level"`
	Type    string `yaml:"Type"`
	Color   bool   `yaml:"Color"`
}

type FileConfig struct {
	Enabled bool   `yaml:"Enabled"`
	Level   string `yaml:"Level"`
	Path    string `yaml:"Path"`
}

type AlloyConfig struct {
	Enabled    bool    `yaml:"Enabled"`
	Level      string  `yaml:"Level"`
	Url        string  `yaml:"Url"`
	RetryTimes int     `yaml:"RetryTimes"`
	RetryDelay float64 `yaml:"RetryDelay"`
}

type EmailConfig struct {
	Enabled bool   `yaml:"Enabled"`
	Level   string `yaml:"Level"`
}

type SMTPConfig struct {
	Host        string   `yaml:"Host"`
	Port        int      `yaml:"Port"`
	Username    string   `yaml:"Username"`
	Password    string   `yaml:"Password"`
	TLS         bool     `yaml:"TLS"`
	DefaultFrom string   `yaml:"DefaultFrom"`
	Recipients  []string `yaml:"Recipients"`
}

type Config struct {
	App     AppConfig     `yaml:"App"`
	Console ConsoleConfig `yaml:"Console"`
	File    FileConfig    `yaml:"File"`
	Alloy   AlloyConfig   `yaml:"Alloy"`
	Email   EmailConfig   `yaml:"Email"`
	SMTP    SMTPConfig    `yaml:"SMTP"`
}

type ConfigLoader struct {
	config *Config
	mu     sync.RWMutex
}

var (
	configInstance *ConfigLoader
	once           sync.Once
)

func GetConfigLoader() *ConfigLoader {
	once.Do(func() {
		configInstance = &ConfigLoader{}
		configInstance.load()
	})
	return configInstance
}

func (c *ConfigLoader) load() {
	c.mu.Lock()
	defer c.mu.Unlock()

	currentDir := getCurrentDir()
	configPath := filepath.Join(currentDir, "..", "..", "config.yaml")

	configPath = filepath.Clean(configPath)

	data, err := os.ReadFile(configPath)
	if err != nil {
		fmt.Printf("Failed to read config file from %s: %v\n", configPath, err)
		c.config = c.getDefaultConfig()
		return
	}

	var config Config
	if err := yaml.Unmarshal(data, &config); err != nil {
		fmt.Printf("Failed to parse config file: %v\n", err)
		c.config = c.getDefaultConfig()
		return
	}

	c.config = &config
}

func (c *ConfigLoader) getDefaultConfig() *Config {
	return &Config{
		App: AppConfig{
			Name:       "Server Log",
			Env:        "dev",
			Type:       "JSON",
			Time:       true,
			Meta:       "",
			Level:      "TRACE",
			InstanceId: "",
		},
		Console: ConsoleConfig{
			Enabled: true,
			Level:   "INFO",
			Type:    "TEXT",
			Color:   true,
		},
		File: FileConfig{
			Enabled: false,
			Level:   "INFO",
			Path:    "./logs/server.log",
		},
		Alloy: AlloyConfig{
			Enabled:    true,
			Level:      "INFO",
			Url:        "http://localhost:7788/loki/api/v1/push",
			RetryTimes: 3,
			RetryDelay: 1.0,
		},
		Email: EmailConfig{
			Enabled: true,
			Level:   "ERROR",
		},
		SMTP: SMTPConfig{
			Host:        "smtp.qq.com",
			Port:        465,
			Username:    "haxxorbunny@qq.com",
			Password:    "REDACTED_SMTP_PASSWORD",
			TLS:         true,
			DefaultFrom: "haxxorbunny@qq.com",
			Recipients:  []string{"chengkelfan@qq.com"},
		},
	}
}

func (c *ConfigLoader) GetConfig() *Config {
	c.mu.RLock()
	defer c.mu.RUnlock()
	return c.config
}

func (c *ConfigLoader) GetAppConfig() map[string]interface{} {
	config := c.GetConfig()
	return map[string]interface{}{
		"appName":    config.App.Name,
		"appEnv":     config.App.Env,
		"logType":    config.App.Type,
		"logTime":    config.App.Time,
		"logMeta":    config.App.Meta,
		"instanceId": config.App.InstanceId,
	}
}

func (c *ConfigLoader) GetConsoleConfig() map[string]interface{} {
	appConfig := c.GetAppConfig()
	config := c.GetConfig()

	result := appConfig
	result["enabled"] = config.Console.Enabled
	result["logLevel"] = config.Console.Level
	result["logType"] = config.Console.Type
	result["logColor"] = config.Console.Color

	return result
}

func (c *ConfigLoader) GetFileConfig() map[string]interface{} {
	appConfig := c.GetAppConfig()
	config := c.GetConfig()

	result := appConfig
	result["enabled"] = config.File.Enabled
	result["logLevel"] = config.File.Level
	result["path"] = config.File.Path

	return result
}

func (c *ConfigLoader) GetAlloyConfig() map[string]interface{} {
	appConfig := c.GetAppConfig()
	config := c.GetConfig()

	result := appConfig
	result["enabled"] = config.Alloy.Enabled
	result["logLevel"] = config.Alloy.Level
	result["url"] = config.Alloy.Url
	result["retryTimes"] = config.Alloy.RetryTimes
	result["retryDelay"] = config.Alloy.RetryDelay

	return result
}

func (c *ConfigLoader) GetEmailConfig() map[string]interface{} {
	appConfig := c.GetAppConfig()
	config := c.GetConfig()

	result := appConfig
	result["enabled"] = config.Email.Enabled
	result["logLevel"] = config.Email.Level
	result["smtpHost"] = config.SMTP.Host
	result["smtpPort"] = config.SMTP.Port
	result["smtpUsername"] = config.SMTP.Username
	result["smtpPassword"] = config.SMTP.Password
	result["useTLS"] = config.SMTP.TLS
	result["defaultFrom"] = config.SMTP.DefaultFrom
	result["recipients"] = config.SMTP.Recipients

	return result
}

func (c *ConfigLoader) SetAppName(name string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.config.App.Name = name
}

func (c *ConfigLoader) String() string {
	data, _ := yaml.Marshal(c.config)
	return string(data)
}
