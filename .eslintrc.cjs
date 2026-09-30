module.exports = {
  root: true,
  env: {
    node: true,
    browser: true,
    es2022: true
  },
  extends: ['eslint:recommended', 'plugin:vue/vue3-essential'],
  parserOptions: {
    ecmaVersion: 'latest',
    sourceType: 'module'
  },
  ignorePatterns: [
    'node_modules/',
    'out/',
    'dist/',
    'dist_electron/',
    'release/',
    'src/assets/'
  ],
  rules: {
    'no-unused-vars': ['warn', { argsIgnorePattern: '^_' }]
  }
}
