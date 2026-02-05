import chalk from 'chalk';
import { MetaLogger, LogLevel, LogType, getLevelName } from './meta.js';

export class ConsoleLogger extends MetaLogger {
    constructor(config = {}) {
        super(config);
        this.logColor = config.logColor ?? true;
    }

    async log(message, level, callerInfo) {
        if (!this.enabled || level < this.logLevel) return;

        const timestamp = this.logTime ? new Date().toISOString().replace('T', ' ').slice(0, 19) : '';

        if (this.logType === LogType.TEXT) {
            let location = '';
            if (callerInfo && callerInfo.file) {
                const fileLine = callerInfo.file + ':' + callerInfo.line;
                location = `(${fileLine}::${callerInfo.function})`;
            }

            const metaParts = [];
            if (this.logMeta) metaParts.push(this.logMeta);
            if (this.appName) metaParts.push(this.appName);
            if (this.appEnv) metaParts.push(this.appEnv);
            if (this.instanceId) metaParts.push(this.instanceId);
            const meta = metaParts.length > 0 ? `[${metaParts.join('|')}]` : '';

            const levelName = getLevelName(level);
            let levelText = `[${levelName}]`;
            let prefix = '';

            if (this.logColor) {
                switch (level) {
                    case LogLevel.TRACE:
                        levelText = chalk.bgBlue.white.bold(`[${levelName}]`);
                        break;
                    case LogLevel.DEBUG:
                        levelText = chalk.bgMagenta.white.bold(`[${levelName}]`);
                        break;
                    case LogLevel.INFO:
                        levelText = chalk.bgGreen.white.bold(`[${levelName}]`);
                        break;
                    case LogLevel.WARN:
                        levelText = chalk.bgYellow.white.bold(`[${levelName}]`);
                        break;
                    case LogLevel.ERROR:
                        levelText = chalk.bgRed.white.bold(`[${levelName}]`);
                        break;
                }

                if (timestamp) prefix = chalk.gray(timestamp) + ' ';
            }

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

            const logLine = `${prefix}${levelText} ${meta} ${location}: ${messageStr}`;
            console.log(logLine);
        } else {
            const logData = {
                level: getLevelName(level),
                message: message,
                ...(callerInfo || {})
            };

            if (this.logTime) logData.time = timestamp;
            if (this.logMeta) logData.meta = this.logMeta;
            if (this.appName) logData.name = this.appName;
            if (this.appEnv) logData.env = this.appEnv;
            if (this.instanceId) logData.instance_id = this.instanceId;

            console.log(JSON.stringify(logData, null, 2));
        }
    }
}
