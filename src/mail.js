import { createTransport } from 'nodemailer';
import { readFile } from 'fs/promises';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import { MetaLogger, LogLevel, getLevelName } from './meta.js';

const __dirname = dirname(fileURLToPath(import.meta.url));

export class EmailLogger extends MetaLogger {
    constructor(config = {}) {
        super(config);

        this.smtpHost = config.smtpHost || "smtp.qq.com";
        this.smtpPort = config.smtpPort || 465;
        this.smtpUsername = config.smtpUsername || "haxxorbunny@qq.com";
        this.smtpPassword = config.smtpPassword || "REDACTED_SMTP_PASSWORD";
        this.useTls = config.useTls ?? true;
        this.defaultFrom = config.defaultFrom || "haxxorbunny@qq.com";
        this.recipients = config.recipients || ["chengkelfan@qq.com"];

        this.htmlTemplate = null;

        this.transporter = createTransport({
            host: this.smtpHost,
            port: this.smtpPort,
            secure: this.useTls,
            auth: {
                user: this.smtpUsername,
                pass: this.smtpPassword
            }
        });
    }

    async loadTemplate() {
        try {
            const templatePath = join(__dirname, '../templates', 'mail.html');
            this.htmlTemplate = await readFile(templatePath, 'utf-8');
        } catch (error) {
            throw new Error(`Failed to load email template: ${error.message}`);
        }
    }

    getColors(level) {
        const colors = {
            [LogLevel.TRACE]: ["#4a86e8", "#4a86e8"],
            [LogLevel.DEBUG]: ["#9fc5e8", "#9fc5e8"],
            [LogLevel.INFO]: ["#6aa84f", "#6aa84f"],
            [LogLevel.WARN]: ["#ff9900", "#ff9900"],
            [LogLevel.ERROR]: ["#cc0000", "#cc0000"],
        };
        return colors[level] || ["#666666", "#666666"];
    }

    formatValue(value) {
        if (value === null || value === undefined) {
            return '';
        }

        if (typeof value === 'object') {
            try {
                return JSON.stringify(value, null, 2);
            } catch (error) {
                return String(value);
            }
        }

        return String(value);
    }

    async log(message, level, meta = {}) {
        if (!this.enabled || level < this.logLevel) return;

        if (!this.htmlTemplate) {
            await this.loadTemplate();
        }

        const [headerColor, levelColor] = this.getColors(level);
        const sendTime = new Date().toLocaleString('zh-CN', {
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hour12: false
        }).replace(/\//g, '-');

        const levelName = getLevelName(level);
        const levelLowerCase = levelName.toLowerCase();
        const levelClass = `level-${levelLowerCase}`;

        const metaData = {};
        if (this.logMeta) {
            metaData['logger'] = this.logMeta;
        }

        if (Object.keys(meta).length > 0) {
            Object.assign(metaData, meta);
        }

        let messageStr;
        if (typeof message === 'object') {
            messageStr = JSON.stringify(message, null, 2);
        } else {
            messageStr = String(message);
        }
        const escapedMessage = this.escapeHtml(messageStr);

        let metaHtml = '';
        if (Object.keys(metaData).length > 0) {
            let metaRows = '';
            for (const [key, value] of Object.entries(metaData)) {
                const formattedValue = this.formatValue(value);
                const escapedKey = this.escapeHtml(key);
                const escapedValue = this.escapeHtml(formattedValue);

                const valueHtml = formattedValue.includes('\n')
                    ? `<pre>${escapedValue}</pre>`
                    : escapedValue;

                metaRows += `<tr><th>${escapedKey}</th><td>${valueHtml}</td></tr>`;
            }

            metaHtml = `
                <h3>📊 元数据</h3>
                <table class="meta-table">
                    ${metaRows}
                </table>
            `;
        }

        let locationHtml = '';
        if (meta.file || meta.line || meta.function) {
            let locationText = '';
            if (meta.file) {
                locationText += meta.file;
                if (meta.line) {
                    locationText += `:${meta.line}`;
                }
            }

            const escapedLocation = this.escapeHtml(locationText);
            locationHtml = `
                <h3>📍 位置信息</h3>
                <table class="meta-table">
                    <tr>
                        <th>文件位置</th>
                        <td><pre>${escapedLocation}</pre></td>
                    </tr>
                </table>
            `;
        }

        let htmlContent = this.htmlTemplate
            .replace(/__LEVEL__/g, levelName)
            .replace(/__APP_NAME__/g, this.appName || 'App')
            .replace(/__HEADER_COLOR__/g, headerColor)
            .replace(/__LEVEL_COLOR__/g, levelColor)
            .replace(/__MESSAGE__/g, escapedMessage)
            .replace(/__SEND_TIME__/g, sendTime)
            .replace(/__LEVEL_CLASS__/g, levelClass)
            .replace(/__APP_ENV__/g, this.appEnv || 'production')
            .replace(/__INSTANCE_ID__/g, this.instanceId || 'unknown')
            .replace(/__META_HTML__/g, metaHtml)
            .replace(/__LOCATION_HTML__/g, locationHtml);

        const mailOptions = {
            from: this.defaultFrom,
            to: this.recipients.join(', '),
            subject: `ServerLog - ${levelName} - ${this.appName || 'App'}`,
            html: htmlContent
        };

        try {
            await this.transporter.sendMail(mailOptions);
            console.log(`邮件发送成功: ${levelName} - ${this.appName}`);
        } catch (error) {
            console.error(`Failed to send email:`, error);
        }
    }

    escapeHtml(text) {
        if (text === null || text === undefined) return '';
        return String(text)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#039;');
    }

    async close() {
        this.transporter.close();
    }
}
