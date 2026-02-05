import { readFileSync } from 'fs';
import { join, dirname } from 'path';
import { parse } from 'yaml';
import { v4 as uuidv4 } from 'uuid';
import { fileURLToPath } from 'url';
import { LogLevel } from './meta.js';

const __dirname = dirname(fileURLToPath(import.meta.url));

export class ConfigLoader {
    static instance = null;

    constructor(configFile) {
        this.configFile = configFile || join(dirname(__dirname), 'config.yaml');
        this.config = this.load();
    }

    static getInstance(configFile) {
        if (!ConfigLoader.instance) {
            ConfigLoader.instance = new ConfigLoader(configFile);
        }
        return ConfigLoader.instance;
    }

    load() {
        try {
            const fileContent = readFileSync(this.configFile, 'utf-8');
            const yamlData = parse(fileContent);
            return this.parseConfig(yamlData);
        } catch (error) {
            console.error(`加载配置文件失败: ${error.message}`);
            throw error;
        }
    }

    parseConfig(data) {
        const appData = data?.App || {};
        const consoleData = data?.Console || {};
        const fileData = data?.File || {};
        const alloyData = data?.Alloy || {};
        const emailData = data?.Email || {};
        const smtpData = data?.SMTP || {};

        let instanceId = appData?.InstanceId || '';
        if (!instanceId) {
            instanceId = uuidv4();
        }

        return {
            app: {
                name: appData?.Name || 'Server Log',
                env: appData?.Env || 'dev',
                logType: appData?.Type || 'JSON',
                time: appData?.Time !== undefined ? appData.Time : true,
                meta: appData?.Meta || '',
                level: this.parseLogLevel(appData?.Level || 'TRACE'),
                instanceId
            },
            console: {
                enabled: consoleData?.Enabled !== undefined ? consoleData.Enabled : true,
                level: this.parseLogLevel(consoleData?.Level || 'INFO'),
                logType: consoleData?.Type || 'TEXT',
                color: consoleData?.Color !== undefined ? consoleData.Color : true
            },
            file: {
                enabled: fileData?.Enabled !== undefined ? fileData.Enabled : false,
                level: this.parseLogLevel(fileData?.Level || 'INFO'),
                path: fileData?.Path || './logs/server.log'
            },
            alloy: {
                enabled: alloyData?.Enabled !== undefined ? alloyData.Enabled : true,
                level: this.parseLogLevel(alloyData?.Level || 'INFO'),
                url: alloyData?.Url || 'http://loki-host.local:7788/loki/api/v1/push',
                retryTimes: alloyData?.RetryTimes || 3,
                retryDelay: alloyData?.RetryDelay || 1.0
            },
            email: {
                enabled: emailData?.Enabled !== undefined ? emailData.Enabled : true,
                level: this.parseLogLevel(emailData?.Level || 'ERROR')
            },
            smtp: {
                host: smtpData?.Host || 'smtp.qq.com',
                port: smtpData?.Port || 465,
                username: smtpData?.Username || 'haxxorbunny@qq.com',
                password: smtpData?.Password || 'REDACTED_SMTP_PASSWORD',
                tls: smtpData?.TLS !== undefined ? smtpData.TLS : true,
                defaultFrom: smtpData?.DefaultFrom || 'haxxorbunny@qq.com',
                recipients: smtpData?.Recipients || ['chengkelfan@qq.com']
            }
        };
    }

    parseLogLevel(level) {
        const levelMap = {
            'TRACE': LogLevel.TRACE,
            'DEBUG': LogLevel.DEBUG,
            'INFO': LogLevel.INFO,
            'WARN': LogLevel.WARN,
            'ERROR': LogLevel.ERROR
        };
        return levelMap[level.toUpperCase()] || LogLevel.INFO;
    }

    getConfig() {
        return this.config;
    }

    getAppConfig() {
        return {
            appName: this.config.app.name,
            appEnv: this.config.app.env,
            logType: this.config.app.logType,
            logTime: this.config.app.time,
            logMeta: this.config.app.meta,
            logLevel: this.config.app.level,
            instanceId: this.config.app.instanceId
        };
    }

    getConsoleConfig() {
        const appConfig = this.getAppConfig();
        return {
            ...appConfig,
            enabled: this.config.console.enabled,
            logLevel: this.config.console.level,
            logType: this.config.console.logType,
            logColor: this.config.console.color
        };
    }

    getFileConfig() {
        const appConfig = this.getAppConfig();
        return {
            ...appConfig,
            enabled: this.config.file.enabled,
            logLevel: this.config.file.level,
            path: this.config.file.path
        };
    }

    getAlloyConfig() {
        const appConfig = this.getAppConfig();
        return {
            ...appConfig,
            enabled: this.config.alloy.enabled,
            logLevel: this.config.alloy.level,
            url: this.config.alloy.url,
            retryTimes: this.config.alloy.retryTimes,
            retryDelay: this.config.alloy.retryDelay
        };
    }

    getEmailConfig() {
        const appConfig = this.getAppConfig();
        return {
            ...appConfig,
            enabled: this.config.email.enabled,
            logLevel: this.config.email.level,
            smtpHost: this.config.smtp.host,
            smtpPort: this.config.smtp.port,
            smtpUsername: this.config.smtp.username,
            smtpPassword: this.config.smtp.password,
            useTls: this.config.smtp.tls,
            defaultFrom: this.config.smtp.defaultFrom,
            recipients: this.config.smtp.recipients
        };
    }

    setAppName(appName) {
        this.config.app.name = appName;
    }
}
