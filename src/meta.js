import { fileURLToPath } from 'url';
import path from 'path';

export const LogLevel = {
    TRACE: 10,
    DEBUG: 20,
    INFO: 30,
    WARN: 40,
    ERROR: 50
};

export const LogType = {
    TEXT: 'TEXT',
    JSON: 'JSON'
};

export function getLevelName(level) {
    for (const [key, value] of Object.entries(LogLevel)) {
        if (value === level) return key;
    }
    return 'UNKNOWN';
}

export function getCallerInfo() {
    const originalPrepareStackTrace = Error.prepareStackTrace;
    let caller = { file: '', line: 0, function: '' };

    try {
        const err = new Error();
        Error.prepareStackTrace = (_, stack) => stack;

        const stack = err.stack;

        if (!stack || !Array.isArray(stack)) {
            return caller;
        }

        const skipFunctions = [
            'getCallerInfo', 'log', 'infoSync', 'debugSync',
            'errorSync', 'warnSync', 'traceSync', 'warningSync',
            'logSync', 'error', 'warn', 'info', 'trace', 'debug'
        ];

        for (let i = 0; i < stack.length; i++) {
            const frame = stack[i];
            const functionName = frame.getFunctionName() || '';
            const fileName = frame.getFileName() || '';

            if (skipFunctions.includes(functionName)) continue;
            if (!fileName) continue;

            let filePath = fileName;

            if (fileName.startsWith('file://')) {
                try {
                    filePath = fileURLToPath(fileName);
                } catch (e) {
                    filePath = fileName;
                }
            }

            const cwd = process.cwd();
            let relativePath;

            try {
                relativePath = path.relative(cwd, filePath);
                if (!relativePath || relativePath.startsWith('..') || path.isAbsolute(relativePath)) {
                    relativePath = filePath;
                } else {
                    relativePath = './' + relativePath;
                }
            } catch (e) {
                relativePath = filePath;
            }

            relativePath = relativePath.replace(/\\/g, '/');

            caller = {
                file: relativePath,
                line: frame.getLineNumber() || 0,
                function: functionName || '<anonymous>'
            };
            break;
        }
    } catch (e) {
    } finally {
        Error.prepareStackTrace = originalPrepareStackTrace;
    }

    return caller;
}

export class MetaLogger {
    constructor(config = {}) {
        this.enabled = config.enabled ?? true;
        this.logType = config.logType || LogType.JSON;
        this.logTime = config.logTime ?? false;
        this.logMeta = config.logMeta || '';
        this.appName = config.appName || 'ServerLog';
        this.logLevel = config.logLevel || LogLevel.INFO;
        this.appEnv = config.appEnv || 'production';
        this.instanceId = config.instanceId || 'default';

        for (const [key, value] of Object.entries(config)) {
            if (!this.hasOwnProperty(key)) {
                this[key] = value;
            }
        }
    }

    async log(message, level, callerInfo) {
        throw new Error('Subclass must implement log method');
    }

    async trace(message, callerInfo) {
        if (this.logLevel > LogLevel.TRACE) return;
        return this.log(message, LogLevel.TRACE, callerInfo);
    }

    async debug(message, callerInfo) {
        if (this.logLevel > LogLevel.DEBUG) return;
        return this.log(message, LogLevel.DEBUG, callerInfo);
    }

    async info(message, callerInfo) {
        if (this.logLevel > LogLevel.INFO) return;
        return this.log(message, LogLevel.INFO, callerInfo);
    }

    async warn(message, callerInfo) {
        if (this.logLevel > LogLevel.WARN) return;
        return this.log(message, LogLevel.WARN, callerInfo);
    }

    async error(message, callerInfo) {
        if (this.logLevel > LogLevel.ERROR) return;
        return this.log(message, LogLevel.ERROR, callerInfo);
    }

    logSync(message, level, callerInfo) {
        this.log(message, level, callerInfo).catch(console.error);
    }

    traceSync(message, callerInfo) {
        this.trace(message, callerInfo).catch(console.error);
    }

    debugSync(message, callerInfo) {
        this.debug(message, callerInfo).catch(console.error);
    }

    infoSync(message, callerInfo) {
        this.info(message, callerInfo).catch(console.error);
    }

    warnSync(message, callerInfo) {
        this.warn(message, callerInfo).catch(console.error);
    }

    errorSync(message, callerInfo) {
        this.error(message, callerInfo).catch(console.error);
    }
}
