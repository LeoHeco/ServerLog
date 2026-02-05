import { ConfigLoader } from './config.js';
import { ConsoleLogger } from './console.js';
import { FileLogger } from './file.js';
import { EmailLogger } from './mail.js';
import { AlloyLogger } from './alloy.js';
import { MetaLogger, LogLevel, getCallerInfo } from './meta.js';

export { LogLevel };

class ServerLogger extends MetaLogger {
    static instance = null;

    constructor(config = {}) {
        if (ServerLogger.instance) {
            return ServerLogger.instance;
        }

        super(config);

        this.config = ConfigLoader.getInstance();

        this.loggers = [
            new ConsoleLogger(this.config.getConsoleConfig()),
            new FileLogger(this.config.getFileConfig()),
            new EmailLogger(this.config.getEmailConfig()),
            new AlloyLogger(this.config.getAlloyConfig()),
        ];

        this.logLevel = LogLevel.TRACE;

        ServerLogger.instance = this;
    }

    async log(message, level, callerInfo) {
        for (const logger of this.loggers) {
            if (logger.enabled && logger.logLevel <= level) {
                const loggerData = { ...(callerInfo || getCallerInfo()) };
                await logger.log(message, level, loggerData);
            }
        }
    }

    async trace(message) {
        const callerInfo = getCallerInfo();
        return super.trace(message, callerInfo);
    }

    async debug(message) {
        const callerInfo = getCallerInfo();
        return super.debug(message, callerInfo);
    }

    async info(message) {
        const callerInfo = getCallerInfo();
        return super.info(message, callerInfo);
    }

    async warn(message) {
        const callerInfo = getCallerInfo();
        return super.warn(message, callerInfo);
    }

    async error(message) {
        const callerInfo = getCallerInfo();
        return super.error(message, callerInfo);
    }

    logSync(message, level) {
        const callerInfo = getCallerInfo();
        super.logSync(message, level, callerInfo);
    }

    traceSync(message) {
        const callerInfo = getCallerInfo();
        super.traceSync(message, callerInfo);
    }

    debugSync(message) {
        const callerInfo = getCallerInfo();
        super.debugSync(message, callerInfo);
    }

    infoSync(message) {
        const callerInfo = getCallerInfo();
        super.infoSync(message, callerInfo);
    }

    warnSync(message) {
        const callerInfo = getCallerInfo();
        super.warnSync(message, callerInfo);
    }

    errorSync(message) {
        const callerInfo = getCallerInfo();
        super.errorSync(message, callerInfo);
    }

    setAppName(appName) {
        for (const logger of this.loggers) {
            logger.appName = appName;
        }
        this.appName = appName;
        this.config.config.app.name = appName;
    }
}

const logger = new ServerLogger();

Object.assign(logger, {
    log: logger.log.bind(logger),
    trace: logger.trace.bind(logger),
    debug: logger.debug.bind(logger),
    info: logger.info.bind(logger),
    warn: logger.warn.bind(logger),
    error: logger.error.bind(logger),
    logSync: logger.logSync.bind(logger),
    traceSync: logger.traceSync.bind(logger),
    debugSync: logger.debugSync.bind(logger),
    infoSync: logger.infoSync.bind(logger),
    warnSync: logger.warnSync.bind(logger),
    errorSync: logger.errorSync.bind(logger),
});

export const setAppName = (appName) => logger.setAppName(appName);

export {
    ServerLogger,
    logger,
};

export const {
    info,
    debug,
    error,
    warn,
    trace,
    log,
    infoSync,
    debugSync,
    errorSync,
    warnSync,
    traceSync,
    logSync
} = logger;

export default logger;
