import { ServerLogger, LogLevel, logger, setAppName } from './src/logger.js';

export {
    ServerLogger,
    LogLevel,
    logger,
    setAppName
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
