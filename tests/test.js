import {
    info, debug, error, warn, trace, setAppName,
    infoSync, debugSync, errorSync, warnSync, traceSync
} from '../index.js';

console.log('开始测试 ServerLog...\n');

setAppName('Test App');

async function runTests() {
    console.log('=== 测试异步日志 ===\n');

    try {
        console.log('测试 TRACE 日志...');
        await trace('测试 TRACE 日志');
        console.log('TRACE 完成');
    } catch (e) {
        console.error('TRACE 出错:', e);
    }

    try {
        console.log('测试 DEBUG 日志...');
        await debug('测试 DEBUG 日志');
        console.log('DEBUG 完成');
    } catch (e) {
        console.error('DEBUG 出错:', e);
    }

    try {
        console.log('测试 INFO 日志...');
        await info('测试 INFO 日志');
        console.log('INFO 完成');
    } catch (e) {
        console.error('INFO 出错:', e);
    }

    try {
        console.log('测试 WARN 日志...');
        await warn('测试 WARN 日志');
        console.log('WARN 完成');
    } catch (e) {
        console.error('WARN 出错:', e);
    }

    try {
        console.log('测试 ERROR 日志...');
        await error('测试 ERROR 日志');
        console.log('ERROR 完成');
    } catch (e) {
        console.error('ERROR 出错:', e);
    }

    console.log('\n=== 测试同步日志 ===\n');

    try {
        traceSync('测试同步 TRACE 日志');
        debugSync('测试同步 DEBUG 日志');
        infoSync('测试同步 INFO 日志');
        warnSync('测试同步 WARN 日志');
        errorSync('测试同步 ERROR 日志');
    } catch (e) {
        console.error('同步日志出错:', e);
    }

    console.log('\n=== 测试 JSON 日志 ===\n');

    try {
        await info({
            userId: 123,
            action: 'test',
            data: { foo: 'bar' },
            timestamp: new Date().toISOString()
        });
        console.log('JSON 日志完成');
    } catch (e) {
        console.error('JSON 日志出错:', e);
    }

    console.log('\n=== 测试完成 ===\n');
}

runTests().catch(console.error);
