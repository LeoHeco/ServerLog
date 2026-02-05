import { MetaLogger, LogType, getLevelName } from './meta.js';

export class AlloyLogger extends MetaLogger {
    constructor(config = {}) {
        super(config);
        this.url = config.url || "http://loki-host.local:7788/loki/api/v1/push";
        this.retryTimes = config.retryTimes || 3;
        this.retryDelay = config.retryDelay || 1000;
    }

    async log(message, level, callerInfo) {
        if (!this.enabled || level < this.logLevel) return;

        const timestampNs = Date.now() * 1000000;
        const levelName = getLevelName(level);
        const labels = {
            job: this.appName || "server_log",
            level: levelName.toLowerCase()
        };

        let logLine;
        if (this.logType === LogType.JSON) {
            const logData = {
                level: levelName,
                message: typeof message === 'object' ? message : String(message)
            };

            if (this.logTime) {
                logData.time = new Date().toISOString().replace('T', ' ').slice(0, 19);
            }
            if (this.appName) {
                logData.name = this.appName;
            }
            if (this.appEnv) {
                logData.env = this.appEnv;
            }
            if (this.instanceId) {
                logData.instance_id = this.instanceId;
            }
            if (this.logMeta) {
                logData.meta = this.logMeta;
            }

            if (callerInfo && callerInfo.file && !callerInfo.file.includes('node:internal')) {
                logData.file = callerInfo.file;
                if (callerInfo.line) logData.line = callerInfo.line;
                if (callerInfo.function) logData.function = callerInfo.function;
            }

            logLine = JSON.stringify(logData);
        } else {
            const file = callerInfo?.file && !callerInfo.file.includes('node:internal') ? callerInfo.file : '';
            const line = callerInfo?.line || 0;
            const functionName = callerInfo?.function || '';
            const location = file ? `(${file}:${line}::${functionName})` : '';

            const metaParts = [];
            if (this.logMeta) metaParts.push(this.logMeta);
            if (this.appName) metaParts.push(this.appName);
            if (this.appEnv) metaParts.push(this.appEnv);
            if (this.instanceId) metaParts.push(this.instanceId);
            const meta = metaParts.join('|');

            const time = this.logTime ? new Date().toISOString().replace('T', ' ').slice(0, 19) : '';

            logLine = `[${levelName}] ${time} ${meta} ${location}: ${message}`;
        }

        const payload = {
            streams: [{
                stream: labels,
                values: [[timestampNs.toString(), logLine]]
            }]
        };

        for (let attempt = 0; attempt < this.retryTimes; attempt++) {
            try {
                const response = await fetch(this.url, {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json'
                    },
                    body: JSON.stringify(payload)
                });

                if (response.status === 200 || response.status === 204) {
                    return;
                } else {
                    const errorText = await response.text();
                    console.error(`Alloy请求失败 (${response.status}): ${errorText}`);
                }
            } catch (error) {
                console.error(`Alloy请求错误 (尝试 ${attempt + 1}/${this.retryTimes}): ${error}`);
            }

            if (attempt < this.retryTimes - 1) {
                await new Promise(resolve => setTimeout(resolve, this.retryDelay));
            }
        }
    }
}
