package logger

import (
	"bytes"
	"crypto/tls"
	"encoding/json"
	"fmt"
	"html/template"
	"net"
	"net/smtp"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"time"
)

func getCurrentDir() string {
	_, filename, _, _ := runtime.Caller(0)
	return filepath.Dir(filename)
}

type EmailLogger struct {
	*BaseLogger
	smtpHost     string
	smtpPort     int
	smtpUsername string
	smtpPassword string
	useTLS       bool
	defaultFrom  string
	recipients   []string
	template     *template.Template
	templateMu   sync.RWMutex
}

type EmailData struct {
	Level       string
	LevelLower  string
	AppName     string
	HeaderColor string
	LevelColor  string
	Message     string
	SendTime    string
	MetaData    map[string]interface{}
	Location    string
	AppEnv      string
	InstanceId  string
}

func NewEmailLogger(config map[string]interface{}) (*EmailLogger, error) {
	baseLogger := NewBaseLogger(config)

	logger := &EmailLogger{
		BaseLogger:   baseLogger,
		smtpHost:     "smtp.qq.com",
		smtpPort:     465,
		smtpUsername: "haxxorbunny@qq.com",
		smtpPassword: "REDACTED_SMTP_PASSWORD",
		useTLS:       true,
		defaultFrom:  "haxxorbunny@qq.com",
		recipients:   []string{"chengkelfan@qq.com"},
	}

	if smtpHost, ok := config["smtpHost"].(string); ok {
		logger.smtpHost = smtpHost
	}
	if smtpPort, ok := config["smtpPort"].(int); ok {
		logger.smtpPort = smtpPort
	}
	if smtpUsername, ok := config["smtpUsername"].(string); ok {
		logger.smtpUsername = smtpUsername
	}
	if smtpPassword, ok := config["smtpPassword"].(string); ok {
		logger.smtpPassword = smtpPassword
	}
	if useTLS, ok := config["useTLS"].(bool); ok {
		logger.useTLS = useTLS
	}
	if defaultFrom, ok := config["defaultFrom"].(string); ok {
		logger.defaultFrom = defaultFrom
	}
	if recipients, ok := config["recipients"].([]string); ok {
		logger.recipients = recipients
	}

	if err := logger.loadTemplate(); err != nil {
		return nil, err
	}

	return logger, nil
}

func (e *EmailLogger) loadTemplate() error {
	currentDir := getCurrentDir()
	templatePath := filepath.Join(currentDir, "..", "..", "templates", "mail.html")

	templatePath = filepath.Clean(templatePath)

	content, err := os.ReadFile(templatePath)
	if err != nil {
		return fmt.Errorf("failed to read template file from %s: %v", templatePath, err)
	}

	tmpl, err := template.New("email").Funcs(template.FuncMap{
		"toJSON": func(v interface{}) string {
			data, err := json.MarshalIndent(v, "", "  ")
			if err != nil {
				return fmt.Sprintf("%v", v)
			}
			return string(data)
		},
		"isComplex": func(v interface{}) bool {
			switch v.(type) {
			case map[string]interface{}, []interface{}, []map[string]interface{}:
				return true
			default:
				return false
			}
		},
		"escapeHTML": func(s string) string {
			return template.HTMLEscapeString(s)
		},
	}).Parse(string(content))

	if err != nil {
		return fmt.Errorf("failed to parse email template: %v", err)
	}

	e.template = tmpl
	return nil
}

func (e *EmailLogger) Log(message interface{}, level LogLevel, callerInfo map[string]interface{}) {
	if !e.Enabled() || level < e.LogLevel() {
		return
	}

	messageStr := e.FormatMessage(message)
	go e.sendEmailAsync(messageStr, level, callerInfo)
}

func (e *EmailLogger) sendEmailAsync(message string, level LogLevel, callerInfo map[string]interface{}) {
	if err := e.sendEmail(message, level, callerInfo); err != nil {
		fmt.Printf("Failed to send email: %v\n", err)
	}
}

func (e *EmailLogger) sendEmail(message string, level LogLevel, callerInfo map[string]interface{}) error {
	e.templateMu.RLock()
	tmpl := e.template
	e.templateMu.RUnlock()

	if tmpl == nil {
		if err := e.loadTemplate(); err != nil {
			return fmt.Errorf("failed to load template: %v", err)
		}
		tmpl = e.template
	}

	headerColor, levelColor := e.getColors(level)

	metaData := make(map[string]interface{})
	if e.LogMeta() != "" {
		metaData["logger"] = e.LogMeta()
	}
	if e.LogTime() {
		metaData["timestamp"] = time.Now().Format("2006-01-02 15:04:05")
	}

	if len(callerInfo) > 0 {
		for k, v := range callerInfo {
			metaData[k] = v
		}
	}

	location := ""
	if file, ok := callerInfo["file"].(string); ok && file != "" {
		line, _ := callerInfo["line"].(int)
		function, _ := callerInfo["function"].(string)
		location = fmt.Sprintf("%s:%d::%s", file, line, function)
	}

	data := EmailData{
		Level:       level.String(),
		LevelLower:  strings.ToLower(level.String()),
		AppName:     e.AppName(),
		HeaderColor: headerColor,
		LevelColor:  levelColor,
		Message:     template.HTMLEscapeString(message),
		SendTime:    time.Now().Format("2006-01-02 15:04:05"),
		MetaData:    metaData,
		Location:    location,
		AppEnv:      e.AppEnv(),
		InstanceId:  e.InstanceId(),
	}

	var htmlContent bytes.Buffer
	if err := tmpl.Execute(&htmlContent, data); err != nil {
		return fmt.Errorf("failed to execute template: %v", err)
	}

	subject := fmt.Sprintf("ServerLog - %s - %s", level.String(), e.AppName())
	body := htmlContent.String()

	from := e.defaultFrom
	to := e.recipients

	msg := []byte(fmt.Sprintf("To: %s\r\n"+
		"From: %s\r\n"+
		"Subject: %s\r\n"+
		"Content-Type: text/html; charset=UTF-8\r\n"+
		"\r\n"+
		"%s",
		strings.Join(to, ","),
		from,
		subject,
		body))

	addr := fmt.Sprintf("%s:%d", e.smtpHost, e.smtpPort)

	if e.useTLS {
		return e.sendEmailTLS(addr, from, to, msg)
	} else {
		auth := smtp.PlainAuth("", e.smtpUsername, e.smtpPassword, e.smtpHost)
		return smtp.SendMail(addr, auth, from, to, msg)
	}
}

func (e *EmailLogger) sendEmailTLS(addr, from string, to []string, msg []byte) error {
	host, _, _ := net.SplitHostPort(addr)

	tlsConfig := &tls.Config{
		InsecureSkipVerify: false,
		ServerName:         host,
	}

	conn, err := tls.Dial("tcp", addr, tlsConfig)
	if err != nil {
		return fmt.Errorf("TLS dial failed: %v", err)
	}
	defer conn.Close()

	client, err := smtp.NewClient(conn, host)
	if err != nil {
		return fmt.Errorf("SMTP client creation failed: %v", err)
	}
	defer client.Close()

	auth := smtp.PlainAuth("", e.smtpUsername, e.smtpPassword, host)
	if err = client.Auth(auth); err != nil {
		return fmt.Errorf("SMTP auth failed: %v", err)
	}

	if err = client.Mail(from); err != nil {
		return fmt.Errorf("SMTP MAIL failed: %v", err)
	}

	for _, recipient := range to {
		if err = client.Rcpt(recipient); err != nil {
			return fmt.Errorf("SMTP RCPT failed for %s: %v", recipient, err)
		}
	}

	w, err := client.Data()
	if err != nil {
		return fmt.Errorf("SMTP DATA failed: %v", err)
	}
	defer w.Close()

	_, err = w.Write(msg)
	if err != nil {
		return fmt.Errorf("SMTP write failed: %v", err)
	}

	return nil
}

func (e *EmailLogger) getColors(level LogLevel) (string, string) {
	switch level {
	case TRACE:
		return "#4a86e8", "#4a86e8"
	case DEBUG:
		return "#9fc5e8", "#9fc5e8"
	case INFO:
		return "#6aa84f", "#6aa84f"
	case WARN:
		return "#ff9900", "#ff9900"
	case ERROR:
		return "#cc0000", "#cc0000"
	default:
		return "#666666", "#666666"
	}
}
