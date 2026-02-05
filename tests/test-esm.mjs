import { logger, infoSync, error, LogLevel } from '../dist/index.js';

function xxx() {
    infoSync('ESM: 测试日志信息');
}

console.log('ESM 测试开始');
await logger.info('ESM: 测试日志信息');
error('ESM: 错误日志测试');
console.log('LogLevel:', LogLevel);
xxx();
console.log('ESM 测试完成');
