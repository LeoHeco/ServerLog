import { writeFile, appendFile, mkdir, access } from 'fs/promises';
import { dirname, resolve } from 'path';
import { MetaLogger, LogType, getLevelName } from './meta.js';

export class FileLogger extends MetaLogger {
    constructor(config = {}) {
        super(config);
        this.logFile = config.path || './logs/server.log';
        this.initialized = false;

        if (this.enabled) {
            this.ensureFile().catch(console.error);
        }
    }

    async ensureFile() {
        try {
            const logDir = dirname(resolve(this.logFile));
            await mkdir(logDir, { recursive: true });

            try {
                await access(this.logFile);
            } catch {
                await writeFile(this.logFile, '', 'utf-8');
            }

            this.initialized = true;
        } catch (error) {
            console.error(`Failed to initialize file logger: ${error}`);
            this.enabled = false;
        }
    }

    async log(message, level, callerInfo) {
        if (!this.enabled || !this.initialized || level < this.logLevel) return;

        try {
            let logLine;

            if (this.logType === LogType.TEXT) {
                let location = '';
                if (callerInfo && callerInfo.file) {
                    const fileLine = callerInfo.file + ':' + callerInfo.line;
                    location = `(${fileLine}::${callerInfo.function})`;
                }

                const timestamp = this.logTime ? new Date().toISOString().replace('T', ' ').slice(0, 19) : '';

                const metaParts = [];
                if (this.logMeta) metaParts.push(this.logMeta);
                if (this.appName) metaParts.push(this.appName);
                if (this.appEnv) metaParts.push(this.appEnv);
                if (this.instanceId) metaParts.push(this.instanceId);
                const meta = metaParts.length > 0 ? `[${metaParts.join('|')}]` : '';

                let messageStr;
                if (typeof message === 'object' && message !== null) {
                    try {
                        messageStr = JSON.stringify(message);
                    } catch (e) {
                        messageStr = String(message);
                    }
                } else {
                    messageStr = String(message);
                }

                const levelName = getLevelName(level);
                logLine = `[${levelName}] ${timestamp} ${meta} ${location}: ${messageStr}\n`;
            } else {
                const logData = {
                    level: getLevelName(level),
                    message: message,
                    ...(callerInfo || {})
                };

                if (this.logTime) logData.time = new Date().toISOString();
                if (this.logMeta) logData.meta = this.logMeta;
                if (this.appName) logData.name = this.appName;
                if (this.appEnv) logData.env = this.appEnv;
                if (this.instanceId) logData.instance_id = this.instanceId;

                logLine = JSON.stringify(logData) + '\n';
            }

            await appendFile(this.logFile, logLine, 'utf-8');
        } catch (error) {
            console.error(`Failed to write to log file: ${error}`);
        }
    }
}
