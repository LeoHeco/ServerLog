const { logger, infoSync, error, LogLevel } = require('../dist/index.cjs');

function xxx() {
    infoSync('ESM: 测试日志信息');
}

console.log('CommonJS 测试开始');
logger.info('CJS: 测试日志信息');
error('CJS: 错误日志测试');
console.log('LogLevel:', LogLevel);
xxx();
console.log('CommonJS 测试完成');
