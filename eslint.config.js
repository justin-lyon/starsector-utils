import js from '@eslint/js'
import prettier from 'eslint-config-prettier'
import vue from 'eslint-plugin-vue'
import { defineConfig, globalIgnores } from 'eslint/config'
import globals from 'globals'

export default defineConfig([
  globalIgnores(['dist', 'src-tauri']),
  js.configs.recommended,
  vue.configs['flat/recommended'],
  // Prettier decides how the code is laid out.
  prettier,
  { files: ['src/**'], languageOptions: { globals: globals.browser } },
  { files: ['scripts/**', 'test/**', '*.js'], languageOptions: { globals: globals.node } },
])
