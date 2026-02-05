const commonjs = require('@rollup/plugin-commonjs');
const { nodeResolve } = require('@rollup/plugin-node-resolve');

module.exports = {
    input: 'index.js',
    output: [
        {
            file: 'dist/index.cjs',
            format: 'cjs',
            exports: 'named',
            interop: 'auto',
            esModule: false
        },
        {
            file: 'dist/index.js',
            format: 'es',
            exports: 'named',
            esModule: true
        }
    ],
    plugins: [
        nodeResolve({
            preferBuiltins: true,
            exportConditions: ['node']
        }),
        commonjs({
            extensions: ['.js'],
            requireReturnsDefault: 'auto',
            ignoreDynamicRequires: true,
            transformMixedEsModules: true
        })
    ],
    external: [
        'nodemailer',
        'yaml',
        'fs',
        'path',
        'url',
        'os',
        'child_process',
        'util',
        'fs/promises',
        'node:fs',
        'node:path',
        'node:url',
        'node:os',
        'node:util'
    ]
};
