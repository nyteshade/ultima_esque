// @ts-check

import stylistic from '@stylistic/eslint-plugin'

export default [
  { ignores: ['build/', 'node_modules/', 'data/', 'native/target/'] },
  {
    files: ['**/*.js', '**/*.mjs'],
    languageOptions: {
      ecmaVersion: 'latest',
      sourceType: 'module',
      globals: {
        console: 'readonly',
        process: 'readonly',
        performance: 'readonly',
        Buffer: 'readonly',
        URL: 'readonly',
        TextDecoder: 'readonly',
        structuredClone: 'readonly',
        window: 'readonly',
        document: 'readonly',
        fetch: 'readonly',
        HTMLElement: 'readonly',
        AudioContext: 'readonly',
        URLSearchParams: 'readonly',
        KeyboardEvent: 'readonly',
      },
    },
    plugins: { '@stylistic': stylistic },
    rules: {
      // With no semicolons, a line that starts with ( or [ joins the line above it. This
      // catches that before it runs.
      'no-unexpected-multiline': 'error',
      // Naming a variable inside a block the same as one outside it hides the outer one
      // for the whole block, even on the lines above. This catches a use that falls foul
      // of that.
      'no-use-before-define': ['error', { functions: false, variables: true }],
      'no-undef': 'error',
      'no-unused-vars': 'error',
      'prefer-const': 'error',
      '@stylistic/indent': ['error', 2],
      '@stylistic/brace-style': ['error', 'stroustrup'],
      '@stylistic/quotes': ['error', 'single', { avoidEscape: true }],
      '@stylistic/semi': ['error', 'never'],
      '@stylistic/comma-dangle': ['error', 'always-multiline'],
      '@stylistic/max-len': ['error', { code: 100, ignoreUrls: true, ignoreStrings: true }],
      '@stylistic/padding-line-between-statements': [
        'error',
        { blankLine: 'always', prev: '*', next: ['return', 'if', 'for', 'while', 'switch', 'try'] },
      ],
    },
  },
]
